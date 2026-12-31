//! The two on/off facts of a group, as values and not as bare booleans.
//!
//! Pattern: Value Object - a closed two-way choice that carries its own meaning.

/// Whether a group is of a special category (GDPR Art. 9: union, belief, health ...). Memberships of such a group are sensitive:
/// never exported, never mirrored, never seen by an AI, and no arc of the member graph joins a sensitive and an ordinary group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Sensitivity {
    /// An ordinary group.
    #[default]
    Ordinary,
    /// A group of a special category.
    Special,
}

impl Sensitivity {
    /// Whether this is the special category.
    #[must_use]
    pub const fn is_special(self) -> bool {
        matches!(self, Self::Special)
    }
}

/// Whether a group is written into a directory (Kanidm) for those who need rights from it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Mirroring {
    /// Not written to any directory.
    #[default]
    Off,
    /// Written to the directory the module is composed with.
    On,
}

impl Mirroring {
    /// Whether the group is wanted in a directory.
    #[must_use]
    pub const fn is_on(self) -> bool {
        matches!(self, Self::On)
    }
}
