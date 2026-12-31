//! The values of the directory port.
//!
//! Pattern: Value Object - plain data. A person is always a [`PersonRef`], a group an [`ObjectId`]; the kind of a person comes from
//! the person's own record, never from a caller's string.

use fs_core_value::{ObjectId, PersonRef};

/// What a person is, taken from the contract of the person. Only a human is ever written to a directory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PersonKind {
    /// A human.
    Human,
    /// An AI actor.
    Ai,
    /// The record does not say. Treated like an AI: never written.
    Unknown,
}

/// A person with the kind from the person's record: the unit that may be written.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MemberItem {
    /// The person.
    pub person: PersonRef,
    /// The kind from the person's record.
    pub kind: PersonKind,
}

impl MemberItem {
    /// A person with its kind.
    #[must_use]
    pub const fn new(person: PersonRef, kind: PersonKind) -> Self {
        Self { person, kind }
    }
}

/// The name of a member of the directory that no person maps to (the adapter's own spelling, opaque here).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ForeignAccount(pub String);

/// A group as the directory holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectoryGroup {
    /// The group.
    pub group: ObjectId,
    /// The members that map to a person.
    pub members: Vec<PersonRef>,
    /// The members no person maps to. Never removed by an adapter.
    pub foreign: Vec<ForeignAccount>,
}

/// One delta for one group: OUR difference, never the whole list. The group is created when the directory does not hold it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupChange {
    /// The group.
    pub group: ObjectId,
    /// Members to add.
    pub add_members: Vec<MemberItem>,
    /// Members to remove.
    pub remove_members: Vec<MemberItem>,
}

/// What `apply` did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// The group did not exist and was created.
    pub created: bool,
    /// Persons that were added (not those that already were members).
    pub added: Vec<PersonRef>,
    /// Persons that were removed (not those that already were gone).
    pub removed: Vec<PersonRef>,
    /// Persons without an account: left out, the rest was written.
    pub unmapped: Vec<PersonRef>,
}
