//! The conformance rows of the directory contract: every adapter runs the SAME rows.
//!
//! Pattern: Contract test (rows as functions) - each row takes any [`GroupDirectory`] that can also be seeded ([`Seed`]) and returns
//! `Err(sentence)` when the rule is broken. An adapter crate implements [`Seed`] for a test harness around its directory and calls
//! [`run_all`]; [`run_refusing`] is the subset a directory that must refuse everything passes (`NoDirectory`).

mod rows;
mod run;
mod support;

pub use rows::{
    row_codes_stable, row_delta_only, row_foreign_kept, row_idempotent, row_not_a_human_refused,
    row_remove_unknown, row_round_trip, row_unmapped_left_out,
};
pub use run::{run_all, run_refusing};
pub use support::{Row, Seed, group_id, person};
