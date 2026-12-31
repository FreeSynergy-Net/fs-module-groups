//! The mode of an edge, the edge as a stored row and as the plain link the rules read.
//!
//! Pattern: Value Object - immutable pairs of groups with a mode.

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
    /// A new confirmed edge in its first revision.
    #[must_use]
    pub fn new(
        id: ObjectId,
        child: ObjectId,
        parent: ObjectId,
        mode: NestingMode,
        linked: Utc,
        linked_by: PersonRef,
        approved_by: Option<PersonRef>,
    ) -> Self {
        Self {
            id,
            revision: Revision::first(),
            child,
            parent,
            mode,
            linked,
            linked_by,
            approved_by,
        }
    }

    /// The edge with another mode, one revision higher. Whether the new mode fits the tree is checked by `NestingTree::change_mode`.
    #[must_use]
    pub fn with_mode(&self, mode: NestingMode) -> Self {
        Self {
            mode,
            revision: self.revision.next(),
            ..self.clone()
        }
    }

    /// The edge as the rules read it.
    #[must_use]
    pub const fn link(&self) -> Link {
        Link::new(self.child, self.parent, self.mode)
    }
}
