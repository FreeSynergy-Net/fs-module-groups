//! Reading a confirmed edge.
//!
//! Pattern: Value Object (getters only): the fields are crate-private; an edge is made by `Nesting::new` and changed by `with_mode`.

use super::mode::{Nesting, NestingMode};
use fs_core_time::Utc;
use fs_core_value::{ObjectId, PersonRef, Revision};

impl Nesting {
    /// The id of the row.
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

    /// How the edge acts.
    #[must_use]
    pub const fn mode(&self) -> NestingMode {
        self.mode
    }

    /// When it was linked.
    #[must_use]
    pub const fn linked(&self) -> Utc {
        self.linked
    }

    /// Who asked for it, or set it at once with the right on both sides.
    #[must_use]
    pub const fn linked_by(&self) -> &PersonRef {
        &self.linked_by
    }

    /// Who agreed on the other side; `None` when `linked_by` manages both.
    #[must_use]
    pub const fn approved_by(&self) -> Option<&PersonRef> {
        self.approved_by.as_ref()
    }
}
