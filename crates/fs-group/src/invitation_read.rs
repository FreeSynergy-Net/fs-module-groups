//! Reading an invitation.
//!
//! Pattern: Value Object (getters only): the fields are crate-private, so the only changes of an invitation are the checked methods
//! `pending`, `answered_by` and `revoked`.

use crate::invitation::{Invitation, InvitationState};
use crate::role::RoleRef;
use fs_core_time::Utc;
use fs_core_value::{ObjectId, PersonRef, Revision};

impl Invitation {
    /// The id.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }

    /// The state counter.
    #[must_use]
    pub const fn revision(&self) -> Revision {
        self.revision
    }

    /// The group.
    #[must_use]
    pub const fn group(&self) -> ObjectId {
        self.group
    }

    /// Who is invited.
    #[must_use]
    pub const fn invitee(&self) -> &PersonRef {
        &self.invitee
    }

    /// The role offered; `None` is a plain member.
    #[must_use]
    pub const fn role(&self) -> Option<&RoleRef> {
        self.role.as_ref()
    }

    /// Where it stands (see `state_at` for the reading at a time).
    #[must_use]
    pub const fn state(&self) -> InvitationState {
        self.state
    }

    /// `None` never runs out.
    #[must_use]
    pub const fn expires(&self) -> Option<Utc> {
        self.expires
    }

    /// Who invited.
    #[must_use]
    pub const fn invited_by(&self) -> &PersonRef {
        &self.invited_by
    }

    /// When it was sent.
    #[must_use]
    pub const fn sent(&self) -> Utc {
        self.sent
    }

    /// When it was answered, revoked or found expired.
    #[must_use]
    pub const fn answered(&self) -> Option<Utc> {
        self.answered
    }
}
