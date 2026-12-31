//! Who may see the member list of a group.
//!
//! Pattern: Specification - a small pure rule over the standing of the asker; the standing itself comes from the host (rights,
//! effective membership), never from here.

/// How the asker stands towards a group, ordered from least to most. Fail closed: an asker whose standing is not known is an `Outsider`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Standing {
    /// Not a member, holds no right.
    Outsider,
    /// An effective member (also an inherited one).
    Member,
    /// Holds the right to read (or more but not managing).
    Reader,
    /// Holds the right to manage.
    Manager,
}

/// Who may see the member list (the name and kind of a group are seen by everybody who may read the group).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Visibility {
    /// Everybody who reaches the provider.
    Everyone,
    /// Effective members and holders of the right to read or more.
    #[default]
    Members,
    /// Only holders of the right to manage.
    Managers,
}

impl Visibility {
    /// Whether an asker with this standing may see the member list.
    #[must_use]
    pub fn admits(self, standing: Standing) -> bool {
        match self {
            Self::Everyone => true,
            Self::Members => standing >= Standing::Member,
            Self::Managers => standing >= Standing::Manager,
        }
    }
}
