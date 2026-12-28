# fs-module-groups

The groups module of FreeSynergy on the core line. A group is an object (kind `group`); members, nesting edges and invitations are owned parts of it (kinds `group-membership`, `group-edge`, `group-invitation`). The module is its sheet (`commands.toml`, read by the object host) plus the natives of `fs-groups-natives`: the life of an invitation and the consent of a nesting link.

Groups decide who belongs to what; Kanidm never decides. The directory side (writing the wanted nesting into Kanidm, reading the accounts) is the connection `fs-connection-kanidm`, which asks this module through its words (see CHECKLIST: the directory words), never through code of this module.

Replaces the old repos `fs-groups` and `fs-module-group` (kernel line, never carried as code).

Written with AI assistance (Claude), reviewed by the maintainers.
