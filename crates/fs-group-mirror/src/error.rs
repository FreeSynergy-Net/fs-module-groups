//! `DirectoryError`: why a directory call failed, as stable codes.
//!
//! Pattern: Value Object + catalog - a plain value compared by code; the sentence belongs to the program. A released code is never
//! renamed or reused, and no code or message carries a token, a URL or a name of the store.

use std::fmt;

/// Why a call is refused (the reason inside [`DirectoryError::Refused`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Refusal {
    /// An item that is not a human (an AI or unknown kind) was handed to `apply`.
    NotAHuman,
    /// There is no directory configured (the Null Object).
    NoDirectory,
    /// The group is not in the directory.
    UnknownGroup,
}

impl Refusal {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotAHuman => "not-a-human",
            Self::NoDirectory => "no-directory",
            Self::UnknownGroup => "unknown-group",
        }
    }
}

/// Why a directory call failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DirectoryError {
    /// The directory cannot be reached (network, timeout).
    Unreachable,
    /// The directory or the contract refuses the call, with the reason.
    Refused(Refusal),
    /// The directory changed under the call and the call cannot be applied as it is.
    Conflict,
    /// The service account of the adapter has no right for it.
    NotAllowed,
    /// The directory answered something the adapter cannot read.
    Corrupt,
}

impl DirectoryError {
    /// The stable code (the reason's code for a refusal).
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Unreachable => "unreachable",
            Self::Refused(reason) => reason.code(),
            Self::Conflict => "conflict",
            Self::NotAllowed => "not-allowed",
            Self::Corrupt => "corrupt",
        }
    }
}

impl fmt::Display for DirectoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for DirectoryError {}
