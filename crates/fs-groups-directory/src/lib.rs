//! The groups directory contract: what a directory that mirrors groups must hold, and what it answers.
//!
//! Pattern: Strategy (the directory is a connection, `fs-connection-kanidm`, that implements [`GroupDirectory`]) + Value Object ([`DirectoryGroup`]).
//! The module says what SHOULD be (the wanted state: members and nested groups of every mirrored group); the connection brings its directory to
//! that state. Groups decide, the directory never decides. No runtime, no wire, no product knowledge here: ids are the object ids of the core.
//! Successor of the former `GroupDirectory` / `DirectoryGroup` of the kernel line (`fs-groups-core`).

#![warn(clippy::pedantic)]

mod fault;
mod group;

use std::future::Future;

pub use fault::DirectoryFault;
pub use group::DirectoryGroup;

use fs_core_objects::ObjectId;

/// A directory that mirrors groups. Every call is idempotent; the directory is told the state, never a command sequence.
pub trait GroupDirectory {
    /// Who this directory is: one value per directory, stable across runs and different for two directories of one provider (for example the URL of
    /// the Kanidm instance). The ledger of what was mirrored is kept under it.
    fn directory_id(&self) -> String;

    /// One group by its id, if the directory holds it.
    fn read(
        &self,
        id: ObjectId,
    ) -> impl Future<Output = Result<Option<DirectoryGroup>, DirectoryFault>> + Send;

    /// Every group the directory holds that this module put there (not the groups somebody made by hand).
    fn list(&self) -> impl Future<Output = Result<Vec<DirectoryGroup>, DirectoryFault>> + Send;

    /// Brings the group in the directory to this state. A person the directory cannot map to an account must not stop the rest: everything else (the
    /// removals too) is applied and [`DirectoryFault::Unmapped`] names the people left out.
    fn apply(
        &self,
        group: &DirectoryGroup,
    ) -> impl Future<Output = Result<(), DirectoryFault>> + Send;

    /// Removes the group; removing an absent one is not an error.
    fn remove(&self, id: ObjectId) -> impl Future<Output = Result<(), DirectoryFault>> + Send;
}
