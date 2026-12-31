//! What a link would change, as numbers.
//!
//! Pattern: Value Object (the numbers) + probe - the change is tried on a copy of the tree, so the real tree is never touched. Numbers
//! only, no names: the other side learns nothing about members it may not read.

use super::effective::effective_members;
use super::mode::NestingMode;
use super::tree::NestingTree;
use crate::membership::Membership;
use crate::problem::Refusal;
use fs_core_value::ObjectId;
use std::collections::{BTreeMap, BTreeSet};

/// The effect of adding a link or changing its mode, over the whole closure: also groups far above or below and siblings reached over
/// mixed ways.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestingEffect {
    /// The mode asked for.
    pub mode: NestingMode,
    /// How many groups would get different effective members.
    pub groups_affected: u32,
    /// Persons who would count in at least one more group.
    pub persons_gained: u32,
    /// Persons who would stop counting in at least one group (a change of mode).
    pub persons_lost: u32,
}

fn member_sets(
    tree: &NestingTree,
    memberships: &[Membership],
) -> BTreeMap<ObjectId, BTreeSet<String>> {
    tree.groups
        .keys()
        .map(|g| {
            let people = effective_members(tree, memberships, *g)
                .into_iter()
                .map(|m| m.person.id.canonical());
            (*g, people.collect())
        })
        .collect()
}

fn count(set: &BTreeSet<String>) -> u32 {
    u32::try_from(set.len()).unwrap_or(u32::MAX)
}

impl NestingTree {
    /// What `child` under `parent` with `mode` would change: a new link, or the change of mode when the pair already has a link.
    /// The tree stays as it is. The effect is given only for a change that would be accepted.
    ///
    /// # Errors
    /// The refusal the change would get ([`Self::check`]).
    pub fn effect_of(
        &self,
        memberships: &[Membership],
        child: ObjectId,
        parent: ObjectId,
        mode: NestingMode,
    ) -> Result<NestingEffect, Refusal> {
        let mut probe = self.clone();
        if probe.link_of(child, parent).is_some() {
            probe.change_mode(child, parent, mode)?;
        } else {
            probe.link(child, parent, mode)?;
        }
        let (before, after) = (
            member_sets(self, memberships),
            member_sets(&probe, memberships),
        );
        let (mut gained, mut lost) = (BTreeSet::new(), BTreeSet::new());
        let mut affected = 0_u32;
        for (group, old) in &before {
            let new = &after[group];
            if old != new {
                affected += 1;
                gained.extend(new.difference(old).cloned());
                lost.extend(old.difference(new).cloned());
            }
        }
        Ok(NestingEffect {
            mode,
            groups_affected: affected,
            persons_gained: count(&gained),
            persons_lost: count(&lost),
        })
    }
}
