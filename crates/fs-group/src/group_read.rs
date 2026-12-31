//! Reading a group.
//!
//! Pattern: Value Object (getters only): the fields are crate-private, so a group changes only through `Group::patched`, which
//! re-runs the field checks.

use crate::flags::{Mirroring, Sensitivity};
use crate::group::Group;
use crate::nesting::NestingMode;
use crate::visibility::Visibility;
use fs_core_time::Utc;
use fs_core_value::{Line, ObjectId, PersonRef, Prose, Revision};

impl Group {
    /// The id of the group.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }

    /// The state counter.
    #[must_use]
    pub const fn revision(&self) -> Revision {
        self.revision
    }

    /// The display name.
    #[must_use]
    pub const fn name(&self) -> &Line {
        &self.name
    }

    /// A free label of the person; no logic hangs on it.
    #[must_use]
    pub const fn kind(&self) -> Option<&Line> {
        self.kind.as_ref()
    }

    /// A description.
    #[must_use]
    pub const fn description(&self) -> Option<&Prose> {
        self.description.as_ref()
    }

    /// The mode preselected for new children.
    #[must_use]
    pub const fn default_mode(&self) -> NestingMode {
        self.default_mode
    }

    /// Who sees the member list.
    #[must_use]
    pub const fn visibility(&self) -> Visibility {
        self.visibility
    }

    /// Special category: memberships are sensitive.
    #[must_use]
    pub const fn sensitivity(&self) -> Sensitivity {
        self.sensitivity
    }

    /// Whether the group is written to a directory.
    #[must_use]
    pub const fn mirroring(&self) -> Mirroring {
        self.mirroring
    }

    /// When it was created.
    #[must_use]
    pub const fn created(&self) -> Utc {
        self.created
    }

    /// Who created it.
    #[must_use]
    pub const fn created_by(&self) -> &PersonRef {
        &self.created_by
    }

    /// When it was last changed.
    #[must_use]
    pub const fn updated(&self) -> Utc {
        self.updated
    }
}
