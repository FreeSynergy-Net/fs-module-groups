//! Visibility of the member list and the hiding of sensitive groups from an AI.
//!
//! Pattern: Specification tests.

mod common;

use common::{at, id, person};
use fs_core_value::{CheckedName, Line};
use fs_group::{
    FieldLimits, Group, GroupDraft, Mirroring, NestingMode, Sensitivity, Standing, Visibility,
};
use fs_group_directory_contract::PersonKind;

#[test]
fn everyone_sees_an_open_list_members_need_standing_managers_need_the_right() {
    for s in [
        Standing::Outsider,
        Standing::Member,
        Standing::Reader,
        Standing::Manager,
    ] {
        assert!(Visibility::Everyone.admits(s));
    }
    assert!(!Visibility::Members.admits(Standing::Outsider));
    assert!(Visibility::Members.admits(Standing::Member));
    assert!(Visibility::Members.admits(Standing::Reader));
    assert!(Visibility::Members.admits(Standing::Manager));
    assert!(!Visibility::Managers.admits(Standing::Outsider));
    assert!(!Visibility::Managers.admits(Standing::Member));
    assert!(!Visibility::Managers.admits(Standing::Reader));
    assert!(Visibility::Managers.admits(Standing::Manager));
}

#[test]
fn the_default_is_the_closed_middle() {
    assert_eq!(Visibility::default(), Visibility::Members);
}

fn group(sensitivity: Sensitivity) -> Group {
    let draft = GroupDraft {
        name: Line::parse("Choir").expect("name"),
        kind: None,
        description: None,
        default_mode: NestingMode::BottomUp,
        visibility: Visibility::Members,
        sensitivity,
        mirroring: Mirroring::Off,
    };
    Group::create(id(1), draft, person(1), at(1), &FieldLimits::default()).expect("a group")
}

#[test]
fn a_sensitive_group_is_hidden_from_an_ai_and_from_an_unknown_asker() {
    let special = group(Sensitivity::Special);
    assert!(special.hidden_from(PersonKind::Ai));
    assert!(special.hidden_from(PersonKind::Unknown));
    assert!(!special.hidden_from(PersonKind::Human));
    let ordinary = group(Sensitivity::Ordinary);
    assert!(!ordinary.hidden_from(PersonKind::Ai));
}
