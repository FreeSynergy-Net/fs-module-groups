# Open work - fs-module-group

Stacked heads of the move onto the core line. They land together as one wave (0.5.0, the rename to the plural module name, the consumers).

1. [x] G1 base and contract: new index, old crates removed, `fs-group-directory` (contract), `fs-group-directory-kit` (fake and rows), crate-graph row.
2. [ ] G2 model `fs-group` on core values: Group, Membership, Nesting, NestingRequest, Invitation, roles, visibility, mode on `ObjectId` and `PersonRef`; folds the nesting library.
3. [ ] G3 natives: nesting and invitations (the rules move almost unchanged on the new types; the rows shrink to the kit set).
4. [ ] G4 natives: group, owner, members, history (over the object host; use the host's record history if it keeps one, else a native table).
5. [ ] G5 rights and person facts: rights as native rules over the core grants; person facts through the people module read (agent or AI mark; unknown counts as AI, fail closed).
6. [ ] G6 sheet, settings and serve loop: `commands.toml` words keep their names, setting `groups.directory` (default none), the serve loop on the core module run layer, tests, version 0.5.0, the wave line, the rename; the `release.yml` and `metainfo.xml` follow the new crate names here.
7. [ ] A live run against a throwaway Kanidm and a full security review before any switch-on (own card, not part of the wave).

Carried over from the directory contract (H1):

8. [ ] The adapter carry: the Kanidm connection implements `GroupDirectory`, runs `conformance::run_all` against its test harness, and drops the old group port.
9. [ ] The composition: the setting `groups.directory` ("none" composes `NoDirectory`), the planner `plan_members` in front of every `apply`.
10. [ ] The person link: the account link as data on the person (one to one both ways), and the person kind (`PersonKind`) read from the person's contract; `fs-core-value` has no human or AI kind yet, so the enum lives in the contract until it does.
11. [ ] Nested groups (a group as member of a group) are not in the directory contract yet; add when the group module needs them.
12. [ ] The conformance rows run only by `cargo test` in CI; they were not run locally (check only).

The cards of the removed code (old rights, nesting, invitations, service) were classified outdated by the rewrite: each returns with the head that rebuilds its part. The old text is in git history (`git show ecf8987:CHECKLIST.md`).
