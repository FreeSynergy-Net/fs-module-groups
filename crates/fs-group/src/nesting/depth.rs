//! The depth limit of the member graph.
//!
//! Pattern: Value Object - a limit that carries its own floor rule (parse, don't validate): it can only be lowered.

/// The structural ceiling: a security floor that no caller and no profile may raise. The default and every lower limit come in as data.
const CEILING: u32 = 16;

/// The longest allowed chain of arcs in the member graph (`Single` edges have no arc; 16 arcs are 17 groups). A value above the
/// ceiling is cut to it when the object is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DepthLimit(u32);

impl DepthLimit {
    /// A limit of `arcs` arcs, cut to the ceiling.
    #[must_use]
    pub const fn new(arcs: u32) -> Self {
        Self(if arcs < CEILING { arcs } else { CEILING })
    }

    /// The ceiling itself.
    #[must_use]
    pub const fn ceiling() -> Self {
        Self(CEILING)
    }

    /// The number of arcs.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl Default for DepthLimit {
    fn default() -> Self {
        Self::ceiling()
    }
}
