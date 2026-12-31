//! The group directory contract of the core line.
//!
//! Pattern: Adapter + Port - the group module consumes the port [`GroupDirectory`]; an adapter (the Kanidm connection, later others)
//! implements it. The contract holds the values, the stable error codes, the pure planner [`plan_members`] that never lets an AI or
//! unknown item reach a write, the Null Object [`NoDirectory`] (every call refuses with `no-directory`). The in-memory fake and the conformance rows
//! every adapter runs live in the crate `fs-group-directory-contract-kit`, so this crate depends on core value crates only.
//!
//! Groups are [`fs_core_value::ObjectId`], persons are [`fs_core_value::PersonRef`]. An adapter alone derives its own names for
//! them; this crate names no store. Writes are deltas of OUR difference, never a replace.
#![forbid(unsafe_code)]

mod error;
mod group;
mod no_directory;
mod plan;
mod port;

pub use error::{DirectoryError, Refusal};
pub use group::{Applied, DirectoryGroup, ForeignAccount, GroupChange, MemberItem, PersonKind};
pub use no_directory::NoDirectory;
pub use plan::{HeldBack, HoldReason, Plan, plan_members};
pub use port::GroupDirectory;
