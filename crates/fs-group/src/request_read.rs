//! Reading a nesting request.
//!
//! Pattern: Value Object (getters only): the fields are crate-private, so the only changes of a request are the checked methods
//! `answered` and `withdrawn`.

use crate::nesting::NestingSide;
use crate::request::{NestingRequest, NestingRequestKind, RequestState};
use fs_core_time::Utc;
use fs_core_value::{ObjectId, PersonRef, Revision};

impl NestingRequest {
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

    /// The lower group.
    #[must_use]
    pub const fn child(&self) -> ObjectId {
        self.child
    }

    /// The upper group.
    #[must_use]
    pub const fn parent(&self) -> ObjectId {
        self.parent
    }

    /// What is asked.
    #[must_use]
    pub const fn kind(&self) -> &NestingRequestKind {
        &self.kind
    }

    /// The side whose managers must agree.
    #[must_use]
    pub const fn asked(&self) -> NestingSide {
        self.asked
    }

    /// Where it stands.
    #[must_use]
    pub const fn state(&self) -> RequestState {
        self.state
    }

    /// Who asked.
    #[must_use]
    pub const fn requested_by(&self) -> &PersonRef {
        &self.requested_by
    }

    /// When.
    #[must_use]
    pub const fn requested(&self) -> Utc {
        self.requested
    }

    /// Who answered.
    #[must_use]
    pub const fn answered_by(&self) -> Option<&PersonRef> {
        self.answered_by.as_ref()
    }

    /// When it was answered or withdrawn.
    #[must_use]
    pub const fn answered_at(&self) -> Option<Utc> {
        self.answered
    }
}
