# Open work – fs-module-groups

- [ ] First push after the user creates the repo; the sheet rows (crates/fs-groups-natives/tests/sheet.rs) run only in CI (locally `cargo check` only): read the result; the host may refuse words of the sheet (`host`, `rights`, `choices` on a text field, `dateTime`, `extends = ["Object"]` are guesses).
- [x] The nesting crate `fs-groups-nesting` moved in from `fs-lib-group-nesting` 0.0.3 with its rows.
- [ ] The rules of `fs-groups-nesting` leave `fs-kernel-decision::Decide` for the core operator trait; `kanidm_projection` and `mirror_plan` move to the Kanidm connection; the old repo `fs-lib-group-nesting` is archived by the user after the first tag.
- [ ] Natives as words: `group.nest`, `group.unnest` (call the nesting crate), `group.invite.accept` (membership for the invitee only, expiry against a passed-in time), `group.members.effective`.
- [ ] The directory contract is the crate `fs-groups-directory` (trait `GroupDirectory` read/list/apply/remove + `DirectoryGroup` + `DirectoryFault`, on fs-object ids) served by the Kanidm connection; the module computes the wanted `DirectoryGroup`s (with `fs-groups-nesting::mirror_plan`) and hands them to the connection; the ledger of mirrored edges (the `managed` argument) is a record of the connection. Agree the same shape for the person directory with the people module.
- [ ] The setting `nesting.consent` per group kind (names a decision type); the nest request stays pending until every side's decision type answers Decided; a group made by the admin carries no request (Q39).
- [ ] Owners: several, at least one, visible to everybody; a supervised account cannot be an owner (native check); the three administration levels are roles of the people lane; the open log of actions from above is a host/door feature.
- [ ] Two groups of the same name under one parent, and the rights of a member: not in this module (Kanidm decides membership; door and host check rights).
- [ ] Remove `.fs/ci-patch.toml` before landing; the lock comes from the index.

- [ ] 28.12. Owners are visible to everybody (ruled 17.11.), but the sheet rights are owner-only: add a `sees` rule for the owners part when the host offers one for a part.
- [ ] 28.12. A membership holds EXACTLY one of `member_person` and `member_group` (native rule `exactly_one_member`, row in the natives crate); the natives write the membership, invitation, owners and parents; the person edge refuses a non-person; the invitee alone accepts.
- [ ] 28.12. The labels of the sheet (`groups.*`) become text objects of the text module; `texts/*.mf2` holds exactly the keys of the sheet until then. `metainfo.xml` `fs:needs person@~0.0.4`: check against the people module.
- [ ] 28.12. The group reference of a membership and an invitation is the column `of_group` (`group` is a word the storage engine refuses as a column name). Both columns carry `follows = true` (a membership and an invitation follow their group: hidden while it is gone, removed by the host after a purge).
- [ ] The lock of this repo holds 4 old-git-index lines (fs-kernel-decision, -registry, -types, -types-conformance) from the nesting crate's dependencies: they move to the current index in the old-url wave, and the landing head takes the lock from the index with none left.
