//! Roles of a membership and the level they give.
//!
//! Pattern: Value Object - a role is a reference to a role definition (SKOS / `org:Role`), never a closed enum; only the three
//! well-known roles are named here because they carry rights.

use fs_core_value::Reference;

/// The base of the role IRIs of the well-known roles: `<base>owner`, `<base>manager`, `<base>operator`.
const ROLE_BASE: &str = "https://freesynergy.net/ns/roles/";

/// A reference to a role definition. The definition and its display name live with the people; this module only knows whether a
/// role is one of the well-known ones.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RoleRef(Reference);

impl RoleRef {
    /// A role by its reference.
    #[must_use]
    pub const fn new(reference: Reference) -> Self {
        Self(reference)
    }

    /// The reference.
    #[must_use]
    pub const fn reference(&self) -> &Reference {
        &self.0
    }

    fn well_known(word: &str) -> Self {
        // The base is a fixed absolute IRI and the words are lower-case letters: the text is always a reference.
        Self(Reference::parse(&format!("{ROLE_BASE}{word}")).unwrap_or_else(|_| unreachable!()))
    }

    /// The owner: gives ownership (which includes managing), only through this role.
    #[must_use]
    pub fn owner() -> Self {
        Self::well_known("owner")
    }

    /// The manager: gives the right to manage.
    #[must_use]
    pub fn manager() -> Self {
        Self::well_known("manager")
    }

    /// The operator of the server: only the local command on the server gives it, never a way of this model.
    #[must_use]
    pub fn operator() -> Self {
        Self::well_known("operator")
    }

    /// The level this role gives (`Member` for every role that is not well-known).
    #[must_use]
    pub fn level(&self) -> Level {
        if *self == Self::owner() {
            Level::Owner
        } else if *self == Self::manager() || *self == Self::operator() {
            Level::Manager
        } else {
            Level::Member
        }
    }

    /// Whether the role is an administrator role (manager, owner, operator): never held by an AI or an account of unknown kind.
    #[must_use]
    pub fn is_admin(&self) -> bool {
        self.level() >= Level::Manager
    }
}

/// What a person is in a group, ordered: `Owner` above `Manager` above `Member` above `None`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Level {
    /// Neither a direct member nor a holder of a right.
    None,
    /// A direct member without management.
    Member,
    /// Manages the group.
    Manager,
    /// Owns the group.
    Owner,
}
