//! The sheet of the module runs on the host of the kit: the kinds are registered, the owner makes a group and reads it, a stranger does not.

use std::path::Path;

use fs_core_objects_kit::{Rig, me};

const T0: i64 = 1_794_823_200_000;

#[tokio::test]
async fn the_groups_sheet_registers_and_the_owner_reads_the_group() {
    // The sheet names two kinds of other modules (`Person`, `Role`); the host wants every reference target registered, so the rig reads the
    // sheet with two stand-in kinds appended (a temporary directory of the test; the sheet of the module itself stays as it is).
    let sheet =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../commands.toml"))
            .expect("the sheet is readable");
    let stand_in = |kind: &str, object: &str| {
        format!(
            "\n[[kinds]]\nkind = \"{kind}\"\nai_access = \"no\"\nobject = \"{object}\"\nnames = \"label\"\nlabel = \"stand-in.{kind}\"\nsets = [{{ \"set\" = \"records\", \"version\" = 1 }}]\nfield = [\n  {{ name = \"label\", basic = \"text\", required = true, label = \"stand-in.{kind}.label\" }},\n]\n"
        )
    };
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("groups-sheet-rig");
    std::fs::create_dir_all(&root).expect("a directory for the rig");
    std::fs::write(
        root.join("commands.toml"),
        format!(
            "{sheet}{}{}",
            stand_in("people", "Person"),
            stand_in("roles", "Role")
        ),
    )
    .expect("the rig sheet is written");
    let rig = Rig::open(&root, 1_000_000, T0)
        .await
        .expect("the sheet loads and registers");
    let owner = me(1);
    let grant = owner.write().unwrap();
    let made = rig
        .host
        .create(
            "Group",
            &[("name".to_owned(), "Local chapter".to_owned())],
            &grant,
            T0 + 1,
        )
        .await
        .expect("the owner makes a group");
    assert!(rig.host.get("Group", made.id, &owner).await.is_ok());
    assert_eq!(
        rig.host
            .get("Group", made.id, &me(2))
            .await
            .unwrap_err()
            .code(),
        "record-unseen"
    );
    // The memberships and the invitations carry rules of the module (one member, the invitee alone accepts, the state): the generic words are not
    // offered for them at all.
    for kind in ["GroupMembership", "GroupInvitation"] {
        let refused = rig
            .host
            .create(
                kind,
                &[("label".to_owned(), "direct".to_owned())],
                &grant,
                T0 + 2,
            )
            .await
            .expect_err("a membership or an invitation is not written through the generic words");
        assert_eq!(refused.code(), "word-not-offered", "{kind}");
    }
    // The same holds for a CREATE: a group made through the generic words may not set the owners (one person) or the parents.
    for column in ["owners-1-person", "parents-1-parent", "parents-1-mode"] {
        let refused = rig
            .host
            .create(
                "Group",
                &[
                    ("name".to_owned(), "Sneaky".to_owned()),
                    (column.to_owned(), "x".to_owned()),
                ],
                &grant,
                T0 + 2,
            )
            .await
            .expect_err("a part column of a group is not set by a generic create");
        assert_eq!(refused.code(), "field-read-only", "create {column}");
    }
    // The owners and the parents of a group are written by the module's own words only: a generic update of a part column is refused.
    for column in ["owners-1-person", "parents-1-parent", "parents-1-mode"] {
        let refused = rig
            .host
            .update(
                "Group",
                made.id,
                made.revision,
                &[(column.to_owned(), "x".to_owned())],
                &grant,
                T0 + 3,
            )
            .await
            .expect_err("a part column of a group is not written through the generic words");
        assert_eq!(refused.code(), "field-read-only", "{column}");
    }
}
