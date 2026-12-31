//! The seed trait and the small helpers of the rows.
//!
//! Pattern: Contract test (rows as functions) - see the parent module.

use fs_core_value::{ObjectId, PartyKind, PersonRef, Reference};

use fs_group_directory_contract::{DirectoryError, GroupChange, MemberItem, PersonKind};

/// How a test prepares a directory (the contract cannot create accounts or foreign members itself).
pub trait Seed {
    /// Gives the person an account, so it maps.
    fn map_person(&mut self, person: &PersonRef);
    /// Puts a group with these members (persons must be mapped) and foreign members (names no person maps to) into the directory.
    fn seed_group(&mut self, group: &ObjectId, members: &[PersonRef], foreign: &[&str]);
    /// Another writer removes a member after we read: the directory changes without us.
    fn remove_behind(&mut self, group: &ObjectId, person: &PersonRef);
}

/// The result of one row.
pub type Row = Result<(), String>;

/// A group id for rows: `n` picks one of many.
///
/// # Panics
/// Never: the bytes are a valid version 7 id by construction.
#[must_use]
pub fn group_id(n: u8) -> ObjectId {
    let mut bytes = [0x11; 16];
    bytes[0] = n;
    bytes[6] = 0x70;
    bytes[8] = 0x80;
    ObjectId::from_bytes(bytes).unwrap_or_else(|_| unreachable!("version 7 bytes"))
}

/// A person reference for rows.
///
/// # Panics
/// Never: the text is a valid reference.
#[must_use]
pub fn person(n: u8) -> PersonRef {
    let id = Reference::parse(&format!(
        "urn:uuid:00000000-0000-7000-8000-0000000000{n:02x}"
    ))
    .unwrap_or_else(|_| unreachable!("valid reference"));
    PersonRef {
        id,
        kind: PartyKind::Person,
        frozen_copy: None,
    }
}

pub(super) fn human(n: u8) -> MemberItem {
    MemberItem::new(person(n), PersonKind::Human)
}

pub(super) fn change(
    group: ObjectId,
    add: Vec<MemberItem>,
    remove: Vec<MemberItem>,
) -> GroupChange {
    GroupChange {
        group,
        add_members: add,
        remove_members: remove,
    }
}

pub(super) fn expect(ok: bool, what: &str) -> Row {
    if ok { Ok(()) } else { Err(what.to_owned()) }
}

pub(super) fn failed<T>(what: &str, result: Result<T, DirectoryError>) -> Result<T, String> {
    result.map_err(|error| format!("{what}: failed with {error}"))
}
