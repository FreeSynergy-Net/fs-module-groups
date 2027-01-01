//! The tree of groups and links with the checked ways to change it.
//!
//! Pattern: Aggregate - one object owns the groups' sensitivity and the links; every change asks the rules first and changes nothing
//! on a refusal. `from_parts` loads stored data WITHOUT checking it (old data, restore); every computation stays safe on such data.

use super::depth::DepthLimit;
use super::graph::{arcs, find_cycle, too_deep};
use super::mode::{Link, NestingMode};
use crate::flags::Sensitivity;
use crate::problem::{GroupProblem, Refusal};
use fs_core_value::ObjectId;
use std::collections::BTreeMap;

/// Refuses the first arc that joins a special and an ordinary group; `sensitivity` says what each group is.
fn flow_of(
    mut arcs: impl Iterator<Item = (ObjectId, ObjectId)>,
    sensitivity: impl Fn(ObjectId) -> Option<Sensitivity>,
) -> Result<(), Refusal> {
    arcs.find(|(from, to)| sensitivity(*from) != sensitivity(*to))
        .map_or(Ok(()), |(from, to)| {
            Err(Refusal::naming(GroupProblem::SensitiveFlow, vec![from, to]))
        })
}

/// Groups (with their sensitivity) and the links between them.
#[derive(Clone, Debug, Default)]
pub struct NestingTree {
    pub(crate) groups: BTreeMap<ObjectId, Sensitivity>,
    pub(crate) links: Vec<Link>,
    depth: DepthLimit,
}

impl NestingTree {
    /// An empty tree with this depth limit (a profile may only lower it, see [`DepthLimit`]).
    #[must_use]
    pub fn new(depth: DepthLimit) -> Self {
        Self {
            depth,
            ..Self::default()
        }
    }

    /// A tree from stored state, NOT checked. Use [`Self::problems`] to see what is wrong.
    #[must_use]
    pub fn from_parts(
        depth: DepthLimit,
        groups: Vec<(ObjectId, Sensitivity)>,
        links: Vec<Link>,
    ) -> Self {
        Self {
            groups: groups.into_iter().collect(),
            links,
            depth,
        }
    }

    /// The links the member graph may walk: both ends are groups of the tree and both have the same sensitivity. A tree made by
    /// [`Self::from_parts`] is not checked, so an old link between a sensitive and an ordinary group, or to a group the tree does not
    /// know, is skipped here and never makes a member effective (see [`Self::problems`] for what is wrong).
    #[must_use]
    pub(crate) fn safe_links(&self) -> Vec<Link> {
        self.links
            .iter()
            .filter(
                |l| match (self.groups.get(&l.child), self.groups.get(&l.parent)) {
                    (Some(a), Some(b)) => a == b,
                    _ => false,
                },
            )
            .cloned()
            .collect()
    }

    /// The depth limit that changes apply.
    #[must_use]
    pub const fn depth(&self) -> DepthLimit {
        self.depth
    }

    /// The links in the order they were added.
    #[must_use]
    pub fn links(&self) -> &[Link] {
        &self.links
    }

    /// The sensitivity of a group, `None` when the tree does not know it.
    #[must_use]
    pub fn sensitivity(&self, group: &ObjectId) -> Option<Sensitivity> {
        self.groups.get(group).copied()
    }

    /// The link of this pair, if there is one.
    #[must_use]
    pub fn link_of(&self, child: ObjectId, parent: ObjectId) -> Option<&Link> {
        self.links
            .iter()
            .find(|l| l.child == child && l.parent == parent)
    }

    /// Adds a group.
    ///
    /// # Errors
    /// `DuplicateGroup` when the id exists.
    pub fn add_group(&mut self, id: ObjectId, sensitivity: Sensitivity) -> Result<(), Refusal> {
        if self.groups.contains_key(&id) {
            return Err(Refusal::naming(GroupProblem::DuplicateGroup, vec![id]));
        }
        self.groups.insert(id, sensitivity);
        Ok(())
    }

    fn known(&self, ids: &[ObjectId]) -> Result<(), Refusal> {
        ids.iter()
            .find(|id| !self.groups.contains_key(id))
            .map_or(Ok(()), |id| {
                Err(Refusal::naming(GroupProblem::UnknownGroup, vec![*id]))
            })
    }

    /// The rules of a new or changed link against the other links, in the fixed order: cycle, depth, sensitive flow.
    fn admit(&self, others: &[Link], new: &Link) -> Result<(), Refusal> {
        if let Some(path) = find_cycle(others, new) {
            return Err(Refusal::naming(GroupProblem::Cycle, path));
        }
        if too_deep(others, new, self.depth.get()) {
            return Err(GroupProblem::TooDeep.into());
        }
        flow_of(new.arc().into_iter(), |g| self.groups.get(&g).copied())
    }

    fn without(&self, child: ObjectId, parent: ObjectId) -> Vec<Link> {
        self.links
            .iter()
            .filter(|l| !(l.child == child && l.parent == parent))
            .copied()
            .collect()
    }

    /// Whether `child` under `parent` with `mode` would be accepted, as a new link or as a change of the mode of the link of this
    /// pair; nothing is written.
    ///
    /// # Errors
    /// `UnknownGroup`; `ModeUnchanged` when the pair has the link in this mode; `Cycle` with the path; `TooDeep`; `SensitiveFlow`.
    pub fn check(
        &self,
        child: ObjectId,
        parent: ObjectId,
        mode: NestingMode,
    ) -> Result<Link, Refusal> {
        self.known(&[child, parent])?;
        let new = Link::new(child, parent, mode);
        if self
            .link_of(child, parent)
            .is_some_and(|old| old.mode == mode)
        {
            return Err(GroupProblem::ModeUnchanged.into());
        }
        self.admit(&self.without(child, parent), &new)?;
        Ok(new)
    }

    /// Links `child` under `parent`.
    ///
    /// # Errors
    /// `UnknownGroup`; `AlreadyLinked` (the pair has a link in any mode: use [`Self::change_mode`]); `Cycle` (the self link is
    /// `[A, A]` in every mode); `TooDeep`; `SensitiveFlow`. Nothing changes on an error.
    pub fn link(
        &mut self,
        child: ObjectId,
        parent: ObjectId,
        mode: NestingMode,
    ) -> Result<Link, Refusal> {
        self.known(&[child, parent])?;
        if self.link_of(child, parent).is_some() {
            return Err(Refusal::naming(
                GroupProblem::AlreadyLinked,
                vec![child, parent],
            ));
        }
        let new = self.check(child, parent, mode)?;
        self.links.push(new);
        Ok(new)
    }

    /// Changes the mode of a link; the rules run without the old link.
    ///
    /// # Errors
    /// `UnknownGroup`; `NotLinked`; `ModeUnchanged`; then as [`Self::link`]. Nothing changes on an error.
    pub fn change_mode(
        &mut self,
        child: ObjectId,
        parent: ObjectId,
        mode: NestingMode,
    ) -> Result<Link, Refusal> {
        self.known(&[child, parent])?;
        if self.link_of(child, parent).is_none() {
            return Err(Refusal::naming(
                GroupProblem::NotLinked,
                vec![child, parent],
            ));
        }
        let new = self.check(child, parent, mode)?;
        for link in &mut self.links {
            if link.child == child && link.parent == parent {
                *link = new;
            }
        }
        Ok(new)
    }

    /// Removes a link.
    ///
    /// # Errors
    /// `NotLinked`.
    pub fn unlink(&mut self, child: ObjectId, parent: ObjectId) -> Result<Link, Refusal> {
        let at = self
            .links
            .iter()
            .position(|l| l.child == child && l.parent == parent)
            .ok_or_else(|| Refusal::naming(GroupProblem::NotLinked, vec![child, parent]))?;
        Ok(self.links.remove(at))
    }

    /// Changes the sensitivity of a group.
    ///
    /// # Errors
    /// `UnknownGroup`; `SensitiveFlow` when an arc would then join a special and an ordinary group. Nothing changes on an error.
    pub fn set_sensitivity(
        &mut self,
        group: ObjectId,
        sensitivity: Sensitivity,
    ) -> Result<(), Refusal> {
        self.known(&[group])?;
        flow_of(arcs(&self.links).into_iter(), |g| {
            if g == group {
                Some(sensitivity)
            } else {
                self.groups.get(&g).copied()
            }
        })?;
        self.groups.insert(group, sensitivity);
        Ok(())
    }

    /// Everything wrong in stored data: links of unknown groups, cycles, chains over the limit, arcs between a special and an
    /// ordinary group. Empty for a tree that was only changed through the checked ways.
    #[must_use]
    pub fn problems(&self) -> Vec<Refusal> {
        let mut out = Vec::new();
        for (at, link) in self.links.iter().enumerate() {
            if let Err(refusal) = self.known(&[link.child, link.parent]) {
                out.push(refusal);
                continue;
            }
            let others: Vec<Link> = self
                .links
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != at)
                .map(|(_, l)| *l)
                .collect();
            if let Err(refusal) = self.admit(&others, link) {
                out.push(refusal);
            }
        }
        out
    }
}
