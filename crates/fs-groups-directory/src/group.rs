//! A group as a directory should hold it.
//!
//! Pattern: Value Object - the wanted state of one mirrored group, normalised so two of them compare without caring for order.

use fs_core_objects::ObjectId;

/// A group as a directory should hold it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectoryGroup {
    /// The id of the group object.
    pub id: ObjectId,
    /// The display name.
    pub name: String,
    /// The people listed in this group (person object ids): its direct people and, for a child that is not nested, the people of that child's whole
    /// subtree. A group that carries an administrative right never lists an agent or an unknown person (the module decides; the directory takes it).
    pub members: Vec<ObjectId>,
    /// The child groups nested in this one: only where the edge passes the mirror plan (`fs-groups-nesting`).
    pub nested: Vec<ObjectId>,
}

impl DirectoryGroup {
    /// The same group with its lists sorted and without doubles.
    #[must_use]
    pub fn normalised(mut self) -> Self {
        self.members.sort();
        self.members.dedup();
        self.nested.sort();
        self.nested.dedup();
        self
    }
}
