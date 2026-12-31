//! The conformance rows against the fake and against `NoDirectory`, plus the planner.

use fs_group_directory_contract::{
    DirectoryError, GroupChange, GroupDirectory, HoldReason, MemberItem, NoDirectory, PersonKind,
    plan_members,
};
use fs_group_directory_contract_kit::FakeDirectory;
use fs_group_directory_contract_kit::conformance::{group_id, person, run_all, run_refusing};

#[test]
fn fake_passes_every_row() {
    assert_eq!(run_all(FakeDirectory::new), Ok(()));
}

#[test]
fn no_directory_refuses_everything() {
    assert_eq!(run_refusing(&NoDirectory), Ok(()));
}

#[test]
fn planner_holds_back_ai_and_unknown() {
    let items = [
        MemberItem::new(person(1), PersonKind::Human),
        MemberItem::new(person(2), PersonKind::Ai),
        MemberItem::new(person(3), PersonKind::Unknown),
    ];
    let plan = plan_members(&items);
    assert_eq!(plan.writes, [items[0].clone()]);
    let reasons: Vec<_> = plan.held_back.iter().map(|held| held.reason).collect();
    assert_eq!(reasons, [HoldReason::Ai, HoldReason::Unknown]);
}

#[test]
fn scripted_failure_and_write_count() {
    let directory = FakeDirectory::new();
    directory.fail_next(DirectoryError::Unreachable);
    assert_eq!(directory.list(), Err(DirectoryError::Unreachable));
    assert!(directory.list().is_ok());
    let delta = GroupChange {
        group: group_id(1),
        add_members: vec![],
        remove_members: vec![],
    };
    directory.apply(&delta).expect("create");
    directory.apply(&delta).expect("again");
    assert_eq!(directory.writes(), 1);
}
