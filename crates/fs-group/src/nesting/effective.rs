//! Effective membership: who counts in a group over the arcs of the member graph, and from where.
//!
//! Pattern: Specification - one pure function over the links and the direct memberships: the direct members of a group and of every
//! group with an arc way into it (`BottomUp` and `TopDown` arcs may mix, like a directory's `memberof`). One breadth-first search; the
//! first find per source is the shortest way. Memberships that do not count (an AI, an administrator of unknown kind) and former
//! members are left out; foreign directory accounts are not persons and are left out: a foreign member never becomes a
//! person's membership, a level or a right through this walk (the walk only ever reads `Member::Person` rows).

use super::graph::{forward, hull};
use super::tree::NestingTree;
use crate::member::Member;
use crate::membership::Membership;
use fs_core_value::{ObjectId, PersonRef};
use std::collections::BTreeMap;

/// "Inherited from `from`", by the shortest way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inherited {
    /// The group the person is a direct member of; `None` once concealed.
    pub from: Option<ObjectId>,
    /// The shortest way from `from` to the asked group, both ends included; empty once concealed.
    pub via: Vec<ObjectId>,
}

impl Inherited {
    /// Applies the rule "hidden source" for an asker who may read only some groups: an unreadable source becomes `None`; when any group
    /// on the way is unreadable the way is empty (the shape of the tree would show otherwise). The asker sees only "inherited".
    #[must_use]
    pub fn concealed(&self, readable: impl Fn(&ObjectId) -> bool) -> Self {
        let from = self.from.filter(&readable);
        let via = if self.via.iter().all(&readable) {
            self.via.clone()
        } else {
            Vec::new()
        };
        Self { from, via }
    }
}

/// A person who counts in a group: each person once, with the origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectiveMember {
    /// The person.
    pub person: PersonRef,
    /// The id of the direct membership in the asked group, if the person has one.
    pub direct: Option<ObjectId>,
    /// One origin per source group, shortest way first.
    pub inherited: Vec<Inherited>,
}

/// A group in which a person counts, with the origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectiveGroup {
    /// The group.
    pub group: ObjectId,
    /// The id of the direct membership of the person in this group, if there is one.
    pub direct: Option<ObjectId>,
    /// One origin per source group, shortest way first.
    pub inherited: Vec<Inherited>,
}

/// The direct memberships that count: current, in force, held by a person.
fn counting(
    memberships: &[Membership],
    group: ObjectId,
) -> impl Iterator<Item = (&PersonRef, &Membership)> {
    memberships.iter().filter_map(move |m| match m.member() {
        Member::Person(person) if m.group() == group && m.is_current() && m.in_force().counts() => {
            Some((person, m))
        }
        _ => None,
    })
}

/// The effective members of `group`, ordered by the text of the person's reference; empty for a group the tree does not know.
#[must_use]
pub fn effective_members(
    tree: &NestingTree,
    memberships: &[Membership],
    group: ObjectId,
) -> Vec<EffectiveMember> {
    if !tree.groups.contains_key(&group) {
        return Vec::new();
    }
    let mut out: BTreeMap<String, EffectiveMember> = BTreeMap::new();
    for source in hull(&tree.safe_links(), group) {
        for (person, row) in counting(memberships, source.group) {
            let entry = out
                .entry(person.id.canonical())
                .or_insert_with(|| EffectiveMember {
                    person: person.clone(),
                    direct: None,
                    inherited: Vec::new(),
                });
            if source.group == group {
                entry.direct.get_or_insert(row.id());
            } else if !entry.inherited.iter().any(|i| i.from == Some(source.group)) {
                entry.inherited.push(Inherited {
                    from: Some(source.group),
                    via: source.via.clone(),
                });
            }
        }
    }
    out.into_values().collect()
}

/// The groups in which `person` counts, ordered by group id. A group the tree does not know is not listed.
#[must_use]
pub fn effective_groups(
    tree: &NestingTree,
    memberships: &[Membership],
    person: &PersonRef,
) -> Vec<EffectiveGroup> {
    let mut out: BTreeMap<ObjectId, EffectiveGroup> = BTreeMap::new();
    let direct_in: Vec<(ObjectId, ObjectId)> = tree
        .groups
        .keys()
        .flat_map(|g| {
            counting(memberships, *g)
                .filter(|(p, _)| p.id == person.id)
                .map(move |(_, m)| (*g, m.id()))
        })
        .collect();
    let links = tree.safe_links();
    for (start, row) in direct_in {
        for target in forward(&links, start)
            .into_iter()
            .filter(|t| tree.groups.contains_key(&t.group))
        {
            let entry = out.entry(target.group).or_insert_with(|| EffectiveGroup {
                group: target.group,
                direct: None,
                inherited: Vec::new(),
            });
            if target.group == start {
                entry.direct.get_or_insert(row);
            } else if !entry.inherited.iter().any(|i| i.from == Some(start)) {
                entry.inherited.push(Inherited {
                    from: Some(start),
                    via: target.via,
                });
            }
        }
    }
    let mut groups: Vec<EffectiveGroup> = out.into_values().collect();
    for g in &mut groups {
        g.inherited
            .sort_by(|a, b| a.via.len().cmp(&b.via.len()).then(a.from.cmp(&b.from)));
    }
    groups
}
