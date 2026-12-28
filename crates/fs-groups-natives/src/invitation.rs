//! The life of an invitation: one transition function.
//!
//! Pattern: State - `pending` moves to `accepted`, `declined`, `revoked` or `expired`; the others are final. Everything that changes an
//! invitation goes through [`InvitationState::on`], so the rules live in one place. The time is turned into `ran_out` by the caller, so
//! tests need no sleep. (Carried unchanged in meaning from the former `fs-groups-core` `invitation_state.rs`; the fault is its own type.)

use std::fmt;

/// The state of an invitation (the words of the field `state` of the sheet).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvitationState {
    /// Waiting for the answer.
    Pending,
    /// The invitee accepted: the membership is made for the invitee only.
    Accepted,
    /// The invitee declined.
    Declined,
    /// The group withdrew it.
    Revoked,
    /// It ran out before the answer.
    Expired,
}

impl InvitationState {
    /// The word of the sheet.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Accepted => "accepted",
            Self::Declined => "declined",
            Self::Revoked => "revoked",
            Self::Expired => "expired",
        }
    }

    /// The state of a word of the sheet.
    #[must_use]
    pub fn of_word(word: &str) -> Option<Self> {
        [
            Self::Pending,
            Self::Accepted,
            Self::Declined,
            Self::Revoked,
            Self::Expired,
        ]
        .into_iter()
        .find(|state| state.word() == word)
    }
}

/// What happens to an invitation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The invitee accepts.
    Accept,
    /// The invitee declines.
    Decline,
    /// The group withdraws it.
    Revoke,
    /// It is found to have run out.
    Expire,
}

/// Why a step is refused: the invitation is no longer pending.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvitationFault {
    /// The state it is in.
    pub from: InvitationState,
    /// The step that was asked.
    pub step: Step,
}

impl fmt::Display for InvitationFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invitation-final-{}", self.from.word())
    }
}

impl std::error::Error for InvitationFault {}

impl InvitationState {
    /// The state after `step`, or why not. `ran_out`: the expiry time has passed; it only matters for `Accept`, which then ends as `Expired`:
    /// the caller stores that and refuses the answer. `Expire` is for the caller that found the time passed.
    ///
    /// # Errors
    /// [`InvitationFault`] when the invitation is not pending.
    pub fn on(self, step: Step, ran_out: bool) -> Result<Self, InvitationFault> {
        if self != Self::Pending {
            return Err(InvitationFault { from: self, step });
        }
        Ok(match step {
            Step::Accept if ran_out => Self::Expired,
            Step::Accept => Self::Accepted,
            Step::Decline => Self::Declined,
            Step::Revoke => Self::Revoked,
            Step::Expire => Self::Expired,
        })
    }
}
