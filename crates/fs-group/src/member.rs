//! Who a membership is held by.
//!
//! Pattern: Value Object - a closed two-way choice: a person of ours, or an account of a foreign directory that no person maps to.

use fs_core_value::PersonRef;
use fs_group_directory_contract::ForeignAccount;

/// A member of a group.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Member {
    /// A person or a profile of ours. A written-down profile may be a member until the real account comes.
    Person(PersonRef),
    /// An account of the foreign directory that no person maps to. It holds no role and no right, is never written back to the
    /// directory by us and never removed by an adapter.
    Foreign(ForeignAccount),
}

impl Member {
    /// The person, when this member is one.
    #[must_use]
    pub const fn person(&self) -> Option<&PersonRef> {
        match self {
            Self::Person(person) => Some(person),
            Self::Foreign(_) => None,
        }
    }
}
