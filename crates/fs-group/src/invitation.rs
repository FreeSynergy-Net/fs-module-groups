//! An invitation to join a group and its life.
//!
//! Pattern: State - a small life (pending, then accepted, declined, revoked or expired) with the transitions as pure functions; only a
//! pending invitation moves. Writing the membership an acceptance leads to is the work of the module, not of this value.

use crate::membership::Membership;
use crate::problem::GroupProblem;
use crate::role::RoleRef;
use fs_core_time::Utc;
use fs_core_value::{ObjectId, PersonRef, Revision};
use fs_group_directory_contract::PersonKind;

/// The state of an invitation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InvitationState {
    /// Waiting for the answer.
    Pending,
    /// The invited person joined.
    Accepted,
    /// The invited person said no.
    Declined,
    /// The inviter or a manager took it back.
    Revoked,
    /// The time ran out before an answer.
    Expired,
}

/// The answer of the invited person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvitationAnswer {
    /// Join.
    Accept,
    /// Do not join.
    Decline,
}

/// An invitation of a person to a group. The fields are crate-private (read them with the getters): the state changes only through
/// the checked methods, so nobody outside the crate can mark an invitation as accepted:
///
/// ```compile_fail,E0616
/// # fn demo(mut invitation: fs_group::Invitation) {
/// invitation.state = fs_group::InvitationState::Accepted;
/// # }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invitation {
    /// The id.
    pub(crate) id: ObjectId,
    /// The state counter.
    pub(crate) revision: Revision,
    /// The group.
    pub(crate) group: ObjectId,
    /// Who is invited.
    pub(crate) invitee: PersonRef,
    /// The role offered; `None` is a plain member.
    pub(crate) role: Option<RoleRef>,
    /// Where it stands.
    pub(crate) state: InvitationState,
    /// `None` never runs out.
    pub(crate) expires: Option<Utc>,
    /// Who invited.
    pub(crate) invited_by: PersonRef,
    /// When it was sent.
    pub(crate) sent: Utc,
    /// When it was answered, declined, revoked or found expired.
    pub(crate) answered: Option<Utc>,
}

impl Invitation {
    /// A new pending invitation.
    #[must_use]
    pub fn pending(
        id: ObjectId,
        group: ObjectId,
        invitee: PersonRef,
        role: Option<RoleRef>,
        expires: Option<Utc>,
        invited_by: PersonRef,
        sent: Utc,
    ) -> Self {
        Self {
            id,
            revision: Revision::first(),
            group,
            invitee,
            role,
            state: InvitationState::Pending,
            expires,
            invited_by,
            sent,
            answered: None,
        }
    }

    /// The state at `now`: a pending invitation past its time reads as `Expired`.
    #[must_use]
    pub fn state_at(&self, now: Utc) -> InvitationState {
        match (self.state, self.expires) {
            (InvitationState::Pending, Some(end)) if end <= now => InvitationState::Expired,
            (state, _) => state,
        }
    }

    fn moved(&self, state: InvitationState, now: Utc) -> Self {
        Self {
            state,
            answered: Some(now),
            revision: self.revision.next(),
            ..self.clone()
        }
    }

    /// The invitation after the invited person answered.
    ///
    /// # Errors
    /// `NotInvitee` when somebody else answers (checked first: nobody learns the state of an invitation that is not theirs);
    /// `NotPending` when it is no longer pending at `now`.
    pub fn answered_by(
        &self,
        who: &PersonRef,
        answer: InvitationAnswer,
        now: Utc,
    ) -> Result<Self, GroupProblem> {
        if who.id != self.invitee.id {
            return Err(GroupProblem::NotInvitee);
        }
        if self.state_at(now) != InvitationState::Pending {
            return Err(GroupProblem::NotPending);
        }
        let state = match answer {
            InvitationAnswer::Accept => InvitationState::Accepted,
            InvitationAnswer::Decline => InvitationState::Declined,
        };
        Ok(self.moved(state, now))
    }

    /// The invitation after it was taken back. Who may do that is a right and is decided by the module.
    ///
    /// # Errors
    /// `NotPending` when it is no longer pending at `now`.
    pub fn revoked(&self, now: Utc) -> Result<Self, GroupProblem> {
        if self.state_at(now) != InvitationState::Pending {
            return Err(GroupProblem::NotPending);
        }
        Ok(self.moved(InvitationState::Revoked, now))
    }

    /// The membership an accepted invitation leads to: the one place that builds a membership from an invitation. The same rules as
    /// for a new membership apply to the kind (an AI or an unknown account is refused).
    ///
    /// # Errors
    /// `InvitationNotAccepted` when the invitation is pending, declined, revoked or expired; the refusals of [`Membership::of_person`].
    pub fn joined(
        &self,
        id: ObjectId,
        kind: PersonKind,
        now: Utc,
    ) -> Result<Membership, GroupProblem> {
        if self.state != InvitationState::Accepted {
            return Err(GroupProblem::InvitationNotAccepted);
        }
        Membership::of_invitation(id, self, kind, self.answered.unwrap_or(now))
    }
}
