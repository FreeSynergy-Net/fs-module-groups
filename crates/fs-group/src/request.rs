//! A request to nest one group in another.
//!
//! Pattern: State - the request of one side to the other (like an invitation, but between groups); only a pending request moves.
//! Whether the answering person manages the asked side is a right and is decided by the module.

use crate::nesting::{NestingMode, NestingSide};
use crate::problem::GroupProblem;
use fs_core_time::Utc;
use fs_core_value::{ObjectId, PersonRef, Revision};

/// What is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NestingRequestKind {
    /// A new edge with this mode.
    Link {
        /// The mode asked for.
        mode: NestingMode,
    },
    /// The mode of an existing edge. When the edge no longer has the mode `from` at approval, the approval is refused (`still_fits`).
    ChangeMode {
        /// The edge.
        nesting: ObjectId,
        /// The mode the asker saw.
        from: NestingMode,
        /// The mode asked for.
        to: NestingMode,
    },
}

impl NestingRequestKind {
    /// Whether the request still fits the edge as it is now: a mode change is meant for the mode `from`.
    ///
    /// # Errors
    /// `Changed` when the edge has another mode now.
    pub fn still_fits(&self, current: NestingMode) -> Result<(), GroupProblem> {
        match self {
            Self::ChangeMode { from, .. } if *from != current => Err(GroupProblem::Changed),
            _ => Ok(()),
        }
    }
}

/// Where a request stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RequestState {
    /// Waiting.
    Pending,
    /// The asked side agreed.
    Approved,
    /// The asked side said no.
    Declined,
    /// The asker took it back, or the edge or a group went away.
    Withdrawn,
}

/// The answer of the asked side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestAnswer {
    /// Agree.
    Approve,
    /// Refuse.
    Decline,
}

/// A request seen from one group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestSide {
    /// This group is the asked side.
    Incoming,
    /// This group is the asking side.
    Outgoing,
}

/// A request to the side the asker does not manage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestingRequest {
    /// The id.
    pub(crate) id: ObjectId,
    /// The state counter.
    pub(crate) revision: Revision,
    /// The lower group.
    pub(crate) child: ObjectId,
    /// The upper group.
    pub(crate) parent: ObjectId,
    /// What is asked.
    pub(crate) kind: NestingRequestKind,
    /// The side whose managers must agree.
    pub(crate) asked: NestingSide,
    /// Where it stands.
    pub(crate) state: RequestState,
    /// Who asked.
    pub(crate) requested_by: PersonRef,
    /// When.
    pub(crate) requested: Utc,
    /// Who answered.
    pub(crate) answered_by: Option<PersonRef>,
    /// When it was answered or withdrawn.
    pub(crate) answered: Option<Utc>,
}

impl NestingRequest {
    /// A new pending request of the asker to the `asked` side.
    #[must_use]
    pub fn pending(
        id: ObjectId,
        child: ObjectId,
        parent: ObjectId,
        kind: NestingRequestKind,
        asked: NestingSide,
        requested_by: PersonRef,
        requested: Utc,
    ) -> Self {
        Self {
            id,
            revision: Revision::first(),
            child,
            parent,
            kind,
            asked,
            state: RequestState::Pending,
            requested_by,
            requested,
            answered_by: None,
            answered: None,
        }
    }

    /// The group of the asked side.
    #[must_use]
    pub const fn asked_group(&self) -> ObjectId {
        match self.asked {
            NestingSide::AsChild => self.child,
            NestingSide::AsParent => self.parent,
        }
    }

    /// This request seen from `group`; `None` when the group is on neither side.
    #[must_use]
    pub fn side_of(&self, group: ObjectId) -> Option<RequestSide> {
        if group == self.asked_group() {
            Some(RequestSide::Incoming)
        } else if group == self.child || group == self.parent {
            Some(RequestSide::Outgoing)
        } else {
            None
        }
    }

    fn moved(
        &self,
        state: RequestState,
        who: Option<PersonRef>,
        now: Utc,
    ) -> Result<Self, GroupProblem> {
        if self.state != RequestState::Pending {
            return Err(GroupProblem::NotPending);
        }
        Ok(Self {
            state,
            answered_by: who,
            answered: Some(now),
            revision: self.revision.next(),
            ..self.clone()
        })
    }

    /// The request after the asked side answered.
    ///
    /// # Errors
    /// `NotPending` when it was answered or withdrawn before.
    pub fn answered(
        &self,
        by: PersonRef,
        answer: RequestAnswer,
        now: Utc,
    ) -> Result<Self, GroupProblem> {
        let state = match answer {
            RequestAnswer::Approve => RequestState::Approved,
            RequestAnswer::Decline => RequestState::Declined,
        };
        self.moved(state, Some(by), now)
    }

    /// The request after the asker took it back, or after the edge or a group it names went away.
    ///
    /// # Errors
    /// `NotPending` when it was answered or withdrawn before.
    pub fn withdrawn(&self, now: Utc) -> Result<Self, GroupProblem> {
        self.moved(RequestState::Withdrawn, None, now)
    }
}
