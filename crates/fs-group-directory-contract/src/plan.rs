//! `plan_members`: the pure planner that keeps AI and unknown items out of every write.
//!
//! Pattern: Strategy (a pure function) - fail closed: only an item of kind human is a write, everything else comes back with a
//! reason. The adapters refuse such an item again; this function is the first of the two locks.

use fs_core_value::PersonRef;

use crate::{MemberItem, PersonKind};

/// Why an item is not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum HoldReason {
    /// An AI actor.
    Ai,
    /// The record does not say what the person is.
    Unknown,
}

/// An item that was held back and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldBack {
    /// The person.
    pub person: PersonRef,
    /// Why not written.
    pub reason: HoldReason,
}

/// The result of planning: what may be written and what is held back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// The human items, in the order given.
    pub writes: Vec<MemberItem>,
    /// The others.
    pub held_back: Vec<HeldBack>,
}

/// Splits items into writes (humans) and held back (AI, unknown).
#[must_use]
pub fn plan_members(items: &[MemberItem]) -> Plan {
    let mut plan = Plan::default();
    for item in items {
        match item.kind {
            PersonKind::Human => plan.writes.push(item.clone()),
            PersonKind::Ai => plan.held_back.push(HeldBack {
                person: item.person.clone(),
                reason: HoldReason::Ai,
            }),
            // Any kind this crate does not know is treated as unknown: fail closed.
            _ => plan.held_back.push(HeldBack {
                person: item.person.clone(),
                reason: HoldReason::Unknown,
            }),
        }
    }
    plan
}
