# FreeSynergy module group

FreeSynergy module `group`: the one source of truth for groups of people and who belongs to them (since when, with which role).

**Status: move onto the core line, in progress.** The old model and service were removed from this head; the module does not build a service or serve a command until the later heads (see `CHECKLIST.md`). What is here:

- `crates/fs-group-directory-contract`: the directory contract (port `GroupDirectory`, values, stable error codes, the planner that never writes an AI or unknown item, `NoDirectory`). Its only dependency is `fs-core-value`.
- `crates/fs-group-directory-contract-kit`: the in-memory `FakeDirectory` and the conformance rows every adapter runs (use as a dev-dependency), and the crate-graph row that keeps the contract free of other dependencies.

**What does NOT belong here:** persons and contact data (module person), accounts and login (Kanidm, fs-access), contracts and pay, resources.

## About the AI help

This repository is written with the help of Claude (Anthropic), an AI (Claude Sonnet 5.5). The commits say so (`Co-Authored-By`).

Licence: MIT OR Apache-2.0.
