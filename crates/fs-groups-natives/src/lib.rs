//! The natives of the groups module. The module is its sheet (`commands.toml`: the kinds group, group-membership, group-invitation);
//! what a sheet cannot say is here: the life of an invitation and the consent of a nesting link.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![warn(clippy::pedantic)]

mod consent;
mod invitation;
mod membership;

pub use consent::{Consent, ConsentSide, NestingConsent};
pub use invitation::{InvitationFault, InvitationState, Step};
pub use membership::{MembershipFault, exactly_one_member};
