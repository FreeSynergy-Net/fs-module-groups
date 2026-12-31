//! The member graph of a set of links: arcs, shortest way, longest chain, cycle and depth checks, the hull of effective members.
//!
//! Pattern: Specification (pure functions over a list of links; groups are `ObjectId`, ordered, so the same data always gives the same
//! answer whatever the order of the links).

use super::mode::Link;
use fs_core_value::ObjectId;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// All arcs of the member graph, each once: a reverse pair of links (one `BottomUp`, one `TopDown`) is one arc.
pub(crate) fn arcs(links: &[Link]) -> Vec<(ObjectId, ObjectId)> {
    let mut seen = BTreeSet::new();
    links
        .iter()
        .filter_map(Link::arc)
        .filter(|arc| seen.insert(*arc))
        .collect()
}

/// A way `from` to `to` over `pairs` (breadth first), when there is one. Of several shortest ways it is the smallest in id order.
fn path(pairs: &[(ObjectId, ObjectId)], from: ObjectId, to: ObjectId) -> Option<Vec<ObjectId>> {
    let mut back: BTreeMap<ObjectId, ObjectId> = BTreeMap::new();
    let mut queue = VecDeque::from([from]);
    while let Some(at) = queue.pop_front() {
        if at == to {
            let mut way = vec![at];
            let mut cur = at;
            while let Some(prev) = back.get(&cur) {
                way.push(*prev);
                cur = *prev;
            }
            way.reverse();
            return Some(way);
        }
        let mut next: Vec<ObjectId> = pairs
            .iter()
            .filter(|(a, _)| *a == at)
            .map(|(_, b)| *b)
            .collect();
        next.sort();
        for b in next {
            if b != from && !back.contains_key(&b) {
                back.insert(b, at);
                queue.push_back(b);
            }
        }
    }
    None
}

/// The longest chain (number of arcs). Safe on a graph with a cycle (old data put in raw): a way that would close a cycle is not
/// followed, so the search ends. Iterative, so a very long chain cannot overflow the stack.
pub(crate) fn longest(pairs: &[(ObjectId, ObjectId)]) -> u32 {
    let mut next: BTreeMap<ObjectId, Vec<ObjectId>> = BTreeMap::new();
    for (a, b) in pairs {
        next.entry(*a).or_default().push(*b);
    }
    for kids in next.values_mut() {
        kids.sort();
        kids.dedup();
    }
    let mut done: BTreeMap<ObjectId, u32> = BTreeMap::new();
    let mut open: BTreeSet<ObjectId> = BTreeSet::new();
    let mut best = 0;
    for start in next.keys().copied() {
        if done.contains_key(&start) {
            continue;
        }
        // A frame: the group, the next child to try, the longest chain found below it so far.
        let mut stack = vec![(start, 0_usize, 0_u32)];
        open.insert(start);
        while let Some(top) = stack.last_mut() {
            let at = top.0;
            let child = next.get(&at).and_then(|kids| kids.get(top.1)).copied();
            top.1 += 1;
            if let Some(k) = child {
                if let Some(d) = done.get(&k) {
                    top.2 = top.2.max(1 + d);
                } else if open.insert(k) {
                    stack.push((k, 0, 0));
                }
                continue;
            }
            let d = top.2;
            stack.pop();
            open.remove(&at);
            done.insert(at, d);
            best = best.max(d);
            if let Some(parent) = stack.last_mut() {
                parent.2 = parent.2.max(1 + d);
            }
        }
    }
    best
}

/// The cycle `new` would close in the member graph (after turning `TopDown` round); a `Single` link has no arc and closes none. The
/// self link is a cycle in every mode. The path starts and ends with the same group.
pub(crate) fn find_cycle(links: &[Link], new: &Link) -> Option<Vec<ObjectId>> {
    if new.child == new.parent {
        return Some(vec![new.child, new.child]);
    }
    let (u, v) = new.arc()?;
    let mut way = path(&arcs(links), v, u)?;
    way.insert(0, u);
    Some(way)
}

/// Whether the member graph with `new` added has a chain of more than `max` arcs (`Single` links do not count).
pub(crate) fn too_deep(links: &[Link], new: &Link, max: u32) -> bool {
    let mut all = arcs(links);
    all.extend(new.arc());
    longest(&all) > max
}

/// A group whose direct members count in the asked group, with the shortest way to it.
pub(crate) struct Source {
    pub(crate) group: ObjectId,
    /// The way `group` to the asked group, both ends included.
    pub(crate) via: Vec<ObjectId>,
}

/// The asked group first (way of one), then every group with an arc way into it, nearest first.
pub(crate) fn hull(links: &[Link], group: ObjectId) -> Vec<Source> {
    let pairs = arcs(links);
    let mut via: BTreeMap<ObjectId, Vec<ObjectId>> = BTreeMap::from([(group, vec![group])]);
    let mut order = vec![group];
    let mut queue = VecDeque::from([group]);
    while let Some(at) = queue.pop_front() {
        let mut before: Vec<ObjectId> = pairs
            .iter()
            .filter(|(_, v)| *v == at)
            .map(|(u, _)| *u)
            .collect();
        before.sort();
        for u in before {
            if !via.contains_key(&u) {
                let mut way = vec![u];
                way.extend(via[&at].iter().copied());
                via.insert(u, way);
                order.push(u);
                queue.push_back(u);
            }
        }
    }
    order
        .into_iter()
        .map(|g| Source {
            group: g,
            via: via[&g].clone(),
        })
        .collect()
}

/// The groups `group` feeds: every group with an arc way out of `group`, nearest first, each with the way from `group` to it.
pub(crate) fn forward(links: &[Link], group: ObjectId) -> Vec<Source> {
    let pairs = arcs(links);
    let mut via: BTreeMap<ObjectId, Vec<ObjectId>> = BTreeMap::from([(group, vec![group])]);
    let mut order = vec![group];
    let mut queue = VecDeque::from([group]);
    while let Some(at) = queue.pop_front() {
        let mut after: Vec<ObjectId> = pairs
            .iter()
            .filter(|(u, _)| *u == at)
            .map(|(_, v)| *v)
            .collect();
        after.sort();
        for v in after {
            if !via.contains_key(&v) {
                let mut way = via[&at].clone();
                way.push(v);
                via.insert(v, way);
                order.push(v);
                queue.push_back(v);
            }
        }
    }
    order
        .into_iter()
        .map(|g| Source {
            group: g,
            via: via[&g].clone(),
        })
        .collect()
}
