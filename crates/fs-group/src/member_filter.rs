//! The selection of memberships a list returns.
//!
//! Pattern: Specification - a small selection rule over `until`, the same in every provider.

use crate::membership::Membership;

/// Which memberships a list returns; the state comes from `until` and is never stored.
///
/// Pattern: Specification - a small selection rule, the same in every provider.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MemberFilter {
    /// Current members only (`until` empty); the default.
    #[default]
    Current,
    /// Former members only (`until` set).
    Former,
    /// Both.
    All,
}

impl MemberFilter {
    /// Whether the membership passes the filter.
    #[must_use]
    pub fn matches(self, membership: &Membership) -> bool {
        match self {
            Self::Current => membership.until().is_none(),
            Self::Former => membership.until().is_some(),
            Self::All => true,
        }
    }
}
