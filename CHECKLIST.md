# Open work - fs-module-group

Stacked heads of the move onto the core line. They land together as one wave (0.5.0, the rename to the plural module name, the consumers).

1. [x] G1 base and contract: new index, old crates removed, `fs-group-directory-contract` (contract), `fs-group-directory-contract-kit` (fake and rows), crate-graph row.
2. [x] G2 model `fs-group` on core values: Group, Membership, Nesting, NestingRequest, Invitation, roles, visibility, mode on `ObjectId` and `PersonRef`; folds the nesting library (the library gets no further release; checked in the live index: only fs-group 0.3.5 and 0.4.1 used it).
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

Carried over from the model head (G2): pure rules that need a store or the host were NOT ported; each returns with the head named here. Old files are in git history (`git show ecf8987:crates/fs-group/src/<file>`), the old contract in the kernel crate `fs-kernel-group-directory` 0.8.6.

13. [ ] G3: the apply side of nesting and invitations over the host: `ops_nest.rs`, `ops_nest_request.rs`, `nest_load.rs`, `nest_write.rs`, `nest_error.rs`, `restore_edges.rs` (re-check of each edge when a group comes back from the trash), `ops_invite.rs`, `ops_invite_answer.rs`, `invite_write.rs`, `provider_invite.rs`, `provider_nest.rs`, `query_nest.rs`, `query_invite.rs`, `edge_mode.rs`; the answer of a request needs `NestingRequestKind::still_fits` and the right on the asked side.
14. [ ] G3: an invitation of an AI or of an account of unknown kind: decide with the person facts (G5) whether the invitation itself is refused (`AiNotMember`) or only the acceptance; `Invitation::pending` takes no kind today.
15. [ ] G4: the owner procedure and the first owner: `owner.rs` (create makes the asker the owner), transfer of ownership, the guard that an owner is never removed (`ops_member_check.rs`), `ops_member.rs`.
16. [ ] G4: the last manager rule (`LastManager` in `ops_member_check.rs` and `ops_member.rs`): a group never loses its last manager; needs the rows of one group.
17. [ ] G4: the trash: `ops_trash.rs` (delete puts the group away with everything on it, restore brings it back), the trash period (30 days in the old contract; it returns as DATA, not a constant), the reserved group name of the operator group (`is_reserved_group_name`, `OPERATOR_GROUP_NAME` of `groups/operator.rs`; it returns as data, not a German word in code).
18. [ ] G4: the history of a group: `history.rs`, `history_codec.rs`, `history_words.rs`, `query_log.rs` (use the host's record history if it keeps one, else a native table); the old `HistoryKind` and the `ChangeKind` stream of `groups/rights.rs`.
19. [ ] G4: rows and the storage mapping: `rows.rs`, `rows_member.rs`, `rows_nesting.rs`, `rows_request.rs`, `rows_invitation.rs`, `store.rs`, `tx.rs`, `index.rs`, `index_load.rs`, `keeper.rs`, `registry.rs`, `as2.rs` (the kind sheets decide which columns the host holds: enum, flags, `until`, references).
20. [ ] G4: the queries with the asker: `asker.rs`, `query.rs`, `query_member.rs` (hidden source: use `Inherited::concealed` and `Group::hidden_from`), the list numbers that count only visible groups.
21. [ ] G5: rights: `Right`, `Grant`, `Reason`, `Scope` and the levels `Server`, `AllGroups`, `Project` of `groups/rights.rs` and `groups/level.rs` (the type `Level` and the roles are in this crate; the scopes and the grants are not), `rights.rs`, `grants.rs`, `holding.rs`, `standing.rs`, `ai_rule.rs` (who may HOLD a right; an AI or unknown account never holds Manage or an admin role: `InForce::of` and `RoleRef::is_admin` are the floor), `ops_right.rs`, `provider_rights.rs`, `query_right.rs`, `admin.rs` and `operator.rs` of the old contract (the intervention, the operator scope that only the local command sets).
22. [ ] G5: person facts: `consumed.rs` (agent and supervision marks, role book) through the people module's read; the kind of a person (`PersonKind`) comes from there, unknown counts as AI; this crate only takes the kind as a parameter.
23. [ ] G6: the add-ons of a group (`groups/addon.rs`) and what the group offers other programs (`groups/provided.rs`: a group as a participant or assignee) return only if the kind sheets need them.
24. [ ] The tests of this crate run in CI only (`cargo test --no-fail-fast`); they were not run locally. Port the remaining pure rows of the old conformance set (`rules_nesting*.rs`, `rules_single_cycle.rs`, `rules_scope_ai.rs`, `rules_until.rs`) as kit rows with G3 and G4.
25. [ ] The nesting kit cases of the old library `tests/` (random, chain, projection, decide kit) are only partly ported (cycle, depth, flow, mode, effective origin, hidden source, effect); the Kanidm projection helper (`projection.rs`) is the directory adapter's work (card 8), the decision-standard rules (`rule_*.rs`) are not used: the rules are plain functions here.
26. [ ] G3: the groups module keeps ONE kind of EFFECTIVE memberships: nesting resolved by its own rules, one row per person and group, no AI or unknown account in it. Other modules' sight reads that kind, never the raw membership table.
27. [ ] G3/G4 (host side): one live membership per invitation: the host refuses a second `Invitation::joined()` result for the same invitation id (the row remembers it in `from_invitation`).

The cards of the removed code (old rights, nesting, invitations, service) were classified outdated by the rewrite: each returns with the head that rebuilds its part. The old text is in git history (`git show ecf8987:CHECKLIST.md`).
- [ ] Card (full read of the core line): the directory contract also refuses REMOVING an AI or unknown item, so a cleanup of such an item by a delta has no path; the security pair decides whether `remove_members` may carry them.
- [ ] Card: `MemberItem` has public fields; say in its doc that the kind of an item comes from the person facts only, never from the item.
- [ ] Card: `Membership::reassessed()` changes `in_force` without a new revision; give it one, with a row.
- [ ] Card (G4): `Invitation::joined()` can be called twice; the store keeps ONE membership row per invitation (a row in the store head).
- [ ] Card: `directory_id()` returns a bare `String`; give it a type.
