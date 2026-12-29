//! Why a directory call did not do what was asked.
//!
//! Pattern: Value Object - a closed list of faults with a stable kebab word each.

use std::fmt;

use fs_core_objects::ObjectId;

/// Why a directory call failed.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DirectoryFault {
    /// The directory cannot be reached or answers nothing in time.
    Unreachable,
    /// The directory refuses the call (rights, a rule of the directory).
    Refused,
    /// The directory cannot do this call at all.
    NotPossible(&'static str),
    /// Everything else was applied; these people have no account in the directory and were left out.
    Unmapped(Vec<ObjectId>),
}

impl DirectoryFault {
    /// The stable word of the fault.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Unreachable => "directory-unreachable",
            Self::Refused => "directory-refused",
            Self::NotPossible(_) => "directory-not-possible",
            Self::Unmapped(_) => "directory-unmapped",
        }
    }
}

impl fmt::Display for DirectoryFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for DirectoryFault {}
