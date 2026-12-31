//! The port `GroupDirectory`.
//!
//! Pattern: Adapter + Port - consumed by the group module, implemented by adapters. It plans nothing: the planner is
//! [`crate::plan_members`] and the group module decides what to write.

use fs_core_value::ObjectId;

use crate::{Applied, DirectoryError, DirectoryGroup, GroupChange};

/// A directory the groups of the family can be mirrored into.
///
/// Rules every implementation keeps (the `conformance` rows check them):
/// 1. a person without an account is left out and returned in `Applied::unmapped`, the rest is written;
/// 2. members no person maps to come back in `DirectoryGroup::foreign` and are never removed;
/// 3. writes are deltas (`add_members`, `remove_members`), never a replace;
/// 4. an item of kind AI or unknown handed to `apply` is refused with `Refusal::NotAHuman`, nothing is written;
/// 5. `apply` twice with the same change changes nothing the second time.
pub trait GroupDirectory {
    /// Names this directory (the adapter's own text, for example its origin); stable for one setting.
    fn directory_id(&self) -> String;

    /// The groups the directory holds that belong to us.
    ///
    /// # Errors
    /// [`DirectoryError`] with a stable code.
    fn list(&self) -> Result<Vec<ObjectId>, DirectoryError>;

    /// One group as the directory holds it.
    ///
    /// # Errors
    /// `Refused(UnknownGroup)` when it is not there; otherwise as [`Self::list`].
    fn read(&self, group: &ObjectId) -> Result<DirectoryGroup, DirectoryError>;

    /// Writes one delta (creating the group when it is not there).
    ///
    /// # Errors
    /// `Refused(NotAHuman)` for an AI or unknown item; otherwise as [`Self::list`].
    fn apply(&self, change: &GroupChange) -> Result<Applied, DirectoryError>;

    /// Removes a group from the directory.
    ///
    /// # Errors
    /// `Refused(UnknownGroup)` when it is not there; otherwise as [`Self::list`].
    fn remove(&self, group: &ObjectId) -> Result<(), DirectoryError>;
}
