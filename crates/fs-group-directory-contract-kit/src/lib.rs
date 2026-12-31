//! The test kit of the group directory contract.
//!
//! Pattern: Fake (test double) + Contract test - [`FakeDirectory`] is an in-memory directory, and [`conformance`] holds the rows every
//! adapter of `fs-group-directory-contract` runs. Use this crate as a dev-dependency only; the contract crate never depends on it, so the
//! contract keeps core value crates as its only dependencies.
#![forbid(unsafe_code)]

pub mod conformance;
mod fake;

pub use fake::FakeDirectory;
