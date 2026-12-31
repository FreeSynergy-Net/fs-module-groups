//! Test helpers: deterministic ids, persons and times.
//!
//! Pattern: none (plain helper functions).
#![allow(dead_code)]

use fs_core_time::Utc;
use fs_core_value::{ObjectId, PartyKind, PersonRef, Reference};
use fs_group::{Member, Membership};
use fs_group_directory_contract::PersonKind;

/// The object id with the number `n` (a version 7 id).
pub fn id(n: u8) -> ObjectId {
    let mut bytes = [0_u8; 16];
    bytes[6] = 0x70;
    bytes[8] = 0x80;
    bytes[15] = n;
    ObjectId::from_bytes(bytes).expect("a version 7 id")
}

/// A person with the number `n`.
pub fn person(n: u8) -> PersonRef {
    PersonRef {
        id: Reference::parse(&format!("urn:uuid:{}", id(100 + n))).expect("a reference"),
        kind: PartyKind::Person,
        frozen_copy: None,
    }
}

/// A time `n` seconds after the epoch.
pub fn at(n: i64) -> Utc {
    Utc::from_millis(n * 1000)
}

/// A current membership of a human with a plain role; the row id is `100 + n` of the group and person numbers combined.
pub fn member(row: u8, group: u8, who: u8) -> Membership {
    Membership::of_person(
        id(row),
        id(group),
        person(who),
        PersonKind::Human,
        None,
        at(1),
        person(0),
    )
    .expect("a human may join")
}

/// The persons of the effective members, by their number in the reference text.
pub fn members_of(list: &[fs_group::nesting::EffectiveMember]) -> Vec<PersonRef> {
    list.iter().map(|m| m.person.clone()).collect()
}

/// Whether the membership is held by this person.
pub fn held_by(m: &Membership, who: u8) -> bool {
    matches!(m.member(), Member::Person(p) if *p == person(who))
}
