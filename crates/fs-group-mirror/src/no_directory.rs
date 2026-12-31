//! `NoDirectory`: the directory that is not there.
//!
//! Pattern: Null Object - the default when no directory is configured. Every call refuses with the stable code `no-directory`; it
//! never pretends to have written or read anything.

use fs_core_value::ObjectId;

use crate::{Applied, DirectoryError, DirectoryGroup, GroupChange, GroupDirectory, Refusal};

/// The directory of "none".
#[derive(Clone, Copy, Debug, Default)]
pub struct NoDirectory;

const REFUSED: DirectoryError = DirectoryError::Refused(Refusal::NoDirectory);

impl GroupDirectory for NoDirectory {
    fn directory_id(&self) -> String {
        "none".to_owned()
    }

    fn list(&self) -> Result<Vec<ObjectId>, DirectoryError> {
        Err(REFUSED)
    }

    fn read(&self, _group: &ObjectId) -> Result<DirectoryGroup, DirectoryError> {
        Err(REFUSED)
    }

    fn apply(&self, _change: &GroupChange) -> Result<Applied, DirectoryError> {
        Err(REFUSED)
    }

    fn remove(&self, _group: &ObjectId) -> Result<(), DirectoryError> {
        Err(REFUSED)
    }
}
