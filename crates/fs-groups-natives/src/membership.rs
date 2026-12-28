//! The rule of a membership that a sheet cannot say: exactly one member.
//!
//! Pattern: Guard - a membership names a person OR a group as its member, never both and never none.

/// Why a membership is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MembershipFault {
    /// Neither a member person nor a member group is named.
    NoMember,
    /// Both a member person and a member group are named.
    TwoMembers,
}

/// Checks that exactly one of the member person and the member group is named.
///
/// # Errors
/// [`MembershipFault::NoMember`] or [`MembershipFault::TwoMembers`].
pub const fn exactly_one_member(has_person: bool, has_group: bool) -> Result<(), MembershipFault> {
    match (has_person, has_group) {
        (true, false) | (false, true) => Ok(()),
        (false, false) => Err(MembershipFault::NoMember),
        (true, true) => Err(MembershipFault::TwoMembers),
    }
}
