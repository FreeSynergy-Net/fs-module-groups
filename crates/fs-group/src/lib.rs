//! The model of the group module on core values.
//!
//! Pattern: Value Object + Specification - plain values (group, membership, nesting, request, invitation, role, visibility) and
//! the pure rules over them: field checks, the cycle and depth rules of nesting, the effective membership as a function over edges.
//! No storage, no service, no host: whatever needs a store (owner procedure, last manager, history, rights) is not here.
//!
//! Groups are [`fs_core_value::ObjectId`], persons are [`fs_core_value::PersonRef`], foreign directory members are
//! [`fs_group_directory_contract::ForeignAccount`]. Every refusal is a stable code ([`GroupProblem`]); an AI or an unknown account is
//! never an admin (fail closed). The nesting rules were the library `fs-lib-group-nesting`; they live in [`nesting`] now.
#![forbid(unsafe_code)]

mod flags;
mod group;
mod group_read;
mod invitation;
mod invitation_read;
mod member;
mod member_filter;
mod membership;
pub mod nesting;
mod problem;
mod request;
mod request_read;
mod role;
mod visibility;

pub use flags::{Mirroring, Sensitivity};
pub use group::{FieldLimits, Group, GroupDraft, GroupPatch};
pub use invitation::{Invitation, InvitationAnswer, InvitationState};
pub use member::Member;
pub use member_filter::MemberFilter;
pub use membership::{InForce, Membership};
pub use nesting::{DepthLimit, Link, Nesting, NestingMode, NestingSide, NestingTree};
pub use problem::{GroupProblem, Refusal};
pub use request::{NestingRequest, NestingRequestKind, RequestAnswer, RequestSide, RequestState};
pub use role::{Level, RoleRef};
pub use visibility::{Standing, Visibility};
