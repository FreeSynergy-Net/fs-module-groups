//! The mode of an edge, the edge as a stored row and as the plain link the rules read.
//!
//! Pattern: Value Object - immutable pairs of groups with a mode.

use crate::problem::GroupProblem;
use crate::request::{NestingRequest, NestingRequestKind, RequestState};
use fs_core_time::Utc;
use fs_core_value::{ObjectId, PersonRef, Revision};

/// How an edge acts in the member graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NestingMode {
    /// The child is a member of the parent: members count upward, the rights of the upper group apply to everyone below.
    BottomUp,
    /// The parent is a member of the child: membership flows down, rights flow up ("chiefs" are members of "deputies").
    TopDown,
    /// Display only: nothing flows, no member and no right; a directory sees flat groups and the edge is not mirrored.
    Single,
}

/// Which side of an edge a group is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NestingSide {
    /// The group is the child (its edges to its parents).
    AsChild,
    /// The group is the parent (its edges to its children).
    AsParent,
}

/// An edge as the rules read it: the child, the parent and the mode, and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Link {
    /// The lower group.
    pub child: ObjectId,
    /// The upper group.
    pub parent: ObjectId,
    /// How the edge acts.
    pub mode: NestingMode,
}

impl Link {
    /// An edge "child belongs to parent".
    #[must_use]
    pub const fn new(child: ObjectId, parent: ObjectId, mode: NestingMode) -> Self {
        Self {
            child,
            parent,
            mode,
        }
    }

    /// The arc of the member graph as `(who becomes a member, of what)`; `Single` has none. `TopDown` turns the edge round.
    #[must_use]
    pub const fn arc(&self) -> Option<(ObjectId, ObjectId)> {
        match self.mode {
            NestingMode::BottomUp => Some((self.child, self.parent)),
            NestingMode::TopDown => Some((self.parent, self.child)),
            NestingMode::Single => None,
        }
    }
}

/// A confirmed edge, one per pair of groups; both sides agreed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nesting {
    /// The id of the row.
    pub(crate) id: ObjectId,
    /// The state counter.
    pub(crate) revision: Revision,
    /// The lower group.
    pub(crate) child: ObjectId,
    /// The upper group.
    pub(crate) parent: ObjectId,
    /// How the edge acts.
    pub(crate) mode: NestingMode,
    /// When it was linked.
    pub(crate) linked: Utc,
    /// Who asked for it, or set it at once with the right on both sides.
    pub(crate) linked_by: PersonRef,
    /// Who agreed on the other side; `None` when `linked_by` manages both.
    pub(crate) approved_by: Option<PersonRef>,
}

impl Nesting {
    /// A new confirmed edge of a person who manages BOTH sides: nobody else had to agree, so there is no `approved_by`.
    #[must_use]
    pub fn by_manager(
        id: ObjectId,
        child: ObjectId,
        parent: ObjectId,
        mode: NestingMode,
        linked: Utc,
        linked_by: PersonRef,
    ) -> Self {
        Self {
            id,
            revision: Revision::first(),
            child,
            parent,
            mode,
            linked,
            linked_by,
            approved_by: None,
        }
    }

    /// The edge an approved request leads to: the one place that names an approver. `linked_by` is the asker, `approved_by` the person
    /// who answered, the mode the one the request asked for.
    ///
    /// # Errors
    /// `RequestNotApproved` when the request is not approved, not a link request, or has no answering person.
    pub fn from_request(
        id: ObjectId,
        request: &NestingRequest,
        linked: Utc,
    ) -> Result<Self, GroupProblem> {
        let (NestingRequestKind::Link { mode }, RequestState::Approved, Some(by)) =
            (request.kind(), request.state(), request.answered_by())
        else {
            return Err(GroupProblem::RequestNotApproved);
        };
        Ok(Self {
            id,
            revision: Revision::first(),
            child: request.child(),
            parent: request.parent(),
            mode: *mode,
            linked,
            linked_by: request.requested_by().clone(),
            approved_by: Some(by.clone()),
        })
    }

    /// The edge with another mode by a person who manages both sides, one revision higher. Whether the new mode fits the tree is checked
    /// by `NestingTree::change_mode`.
    #[must_use]
    pub fn with_mode_by_manager(&self, mode: NestingMode) -> Self {
        Self {
            mode,
            revision: self.revision.next(),
            approved_by: None,
            ..self.clone()
        }
    }

    /// The edge with the mode an approved mode-change request asked for, one revision higher; `approved_by` is the person who answered.
    ///
    /// # Errors
    /// `RequestNotApproved` when the request is not approved, not a mode change, names another edge, or has no answering person;
    /// `Changed` when the edge no longer has the mode the request was made for.
    pub fn with_approved_mode(&self, request: &NestingRequest) -> Result<Self, GroupProblem> {
        let (NestingRequestKind::ChangeMode { nesting, to, .. }, RequestState::Approved, Some(by)) =
            (request.kind(), request.state(), request.answered_by())
        else {
            return Err(GroupProblem::RequestNotApproved);
        };
        if *nesting != self.id {
            return Err(GroupProblem::RequestNotApproved);
        }
        request.kind().still_fits(self.mode)?;
        Ok(Self {
            mode: *to,
            revision: self.revision.next(),
            approved_by: Some(by.clone()),
            ..self.clone()
        })
    }

    /// The edge as the rules read it.
    #[must_use]
    pub const fn link(&self) -> Link {
        Link::new(self.child, self.parent, self.mode)
    }
}
