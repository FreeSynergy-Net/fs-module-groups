//! The sheet of the module runs on the host of the kit: the kinds are registered, the owner makes a group and reads it, a stranger does not.

use std::path::Path;

use fs_object_kit::{Rig, me};

const T0: i64 = 1_794_823_200_000;

#[tokio::test]
async fn the_groups_sheet_registers_and_the_owner_reads_the_group() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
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
}
