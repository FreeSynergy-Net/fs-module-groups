//! Nesting of groups: the edge, its mode, and the pure rules over a set of edges (the former library `fs-lib-group-nesting`).
//!
//! Pattern: Specification - the rules are pure functions and one checked aggregate ([`NestingTree`]) over group ids and edges; they
//! know nothing of storage, of rights or of the host.
//!
//! The stored edge is "child belongs to parent" with a mode. The member graph reads "X is a member of Y", like a directory does:
//! `BottomUp` makes the child a member of the parent, `TopDown` the parent a member of the child, `Single` is a display edge with no
//! arc. Cycles and depth are checked in the member graph only; a cycle of display edges is allowed.

mod depth;
mod effect;
mod effective;
mod graph;
mod mode;
mod mode_read;
mod tree;

pub use depth::DepthLimit;
pub use effect::NestingEffect;
pub use effective::{
    EffectiveGroup, EffectiveMember, Inherited, effective_groups, effective_members,
};
pub use mode::{Link, Nesting, NestingMode, NestingSide};
pub use tree::NestingTree;
