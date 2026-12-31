//! The field rules of a group: limits, the sensitive-not-mirrored rule, patches.
//!
//! Pattern: Specification tests.

mod common;

use common::{at, id, person};
use fs_core_value::{CheckedName, Line, Prose};
use fs_group::{
    FieldLimits, Group, GroupDraft, GroupPatch, GroupProblem, Mirroring, NestingMode, Sensitivity,
    Visibility,
};

fn draft() -> GroupDraft {
    GroupDraft {
        name: Line::parse("Choir").expect("name"),
        kind: Some(Line::parse("club").expect("kind")),
        description: Some(Prose::parse("Sings on Sundays").expect("prose")),
        default_mode: NestingMode::BottomUp,
        visibility: Visibility::Members,
        sensitivity: Sensitivity::Ordinary,
        mirroring: Mirroring::On,
    }
}

fn group() -> Group {
    Group::create(id(1), draft(), person(1), at(1), &FieldLimits::default()).expect("a group")
}

#[test]
fn a_good_draft_makes_a_group_in_its_first_revision() {
    let g = group();
    assert_eq!(g.revision().number(), 1);
    assert_eq!((g.created(), g.updated()), (at(1), at(1)));
    assert!(g.is_mirrored());
}

#[test]
fn too_long_fields_are_each_reported() {
    let limits = FieldLimits {
        name: 3,
        kind: 2,
        description: 5,
    };
    let found = draft().problems(&limits);
    assert_eq!(
        found,
        vec![
            GroupProblem::NameTooLong,
            GroupProblem::KindTooLong,
            GroupProblem::DescriptionTooLong
        ]
    );
    assert_eq!(
        Group::create(id(1), draft(), person(1), at(1), &limits).expect_err("refused"),
        found
    );
}

#[test]
fn a_sensitive_group_is_never_mirrored() {
    let mut d = draft();
    d.sensitivity = Sensitivity::Special;
    assert_eq!(
        d.problems(&FieldLimits::default()),
        vec![GroupProblem::SensitiveNotMirrored]
    );
    d.mirroring = Mirroring::Off;
    assert_eq!(d.problems(&FieldLimits::default()).len(), 0);
}

#[test]
fn a_patch_changes_what_it_names_and_raises_the_revision() {
    let g = group();
    let patch = GroupPatch {
        name: Some(Line::parse("Big choir").expect("name")),
        kind: Some(None),
        visibility: Some(Visibility::Managers),
        ..GroupPatch::default()
    };
    let next = g
        .patched(patch, at(7), &FieldLimits::default())
        .expect("patched");
    assert_eq!(next.name().as_str(), "Big choir");
    assert_eq!(next.kind(), None);
    assert_eq!(next.description(), g.description());
    assert_eq!(next.visibility(), Visibility::Managers);
    assert_eq!(
        (next.revision().number(), next.created(), next.updated()),
        (2, at(1), at(7))
    );
    assert_eq!(g.name().as_str(), "Choir", "the old value is untouched");
}

#[test]
fn a_patch_that_breaks_a_rule_is_refused_and_changes_nothing() {
    let g = group();
    let patch = GroupPatch {
        sensitivity: Some(Sensitivity::Special),
        ..GroupPatch::default()
    };
    let refused = g
        .patched(patch, at(7), &FieldLimits::default())
        .expect_err("mirrored and special");
    assert_eq!(refused, vec![GroupProblem::SensitiveNotMirrored]);
    let both = GroupPatch {
        sensitivity: Some(Sensitivity::Special),
        mirroring: Some(Mirroring::Off),
        ..GroupPatch::default()
    };
    let next = g
        .patched(both, at(7), &FieldLimits::default())
        .expect("fine together");
    assert!(!next.is_mirrored());
}

#[test]
fn problem_codes_are_stable_words_with_a_message_key() {
    use fs_core_code::ErrorCode;
    assert_eq!(GroupProblem::SensitiveFlow.as_str(), "sensitive-flow");
    assert_eq!(GroupProblem::Cycle.to_string(), "group-problem-cycle");
    let names: std::collections::BTreeSet<_> =
        GroupProblem::ALL.iter().map(|p| p.as_str()).collect();
    assert_eq!(
        names.len(),
        GroupProblem::ALL.len(),
        "no two codes share a word"
    );
}

#[test]
fn a_refusal_names_ids_only_never_a_name_of_a_group() {
    use fs_group::{DepthLimit, NestingTree};
    let mut t = NestingTree::new(DepthLimit::default());
    t.add_group(id(1), Sensitivity::Ordinary).expect("group");
    t.add_group(id(2), Sensitivity::Special).expect("group");
    let refusal = t
        .link(id(1), id(2), NestingMode::BottomUp)
        .expect_err("flow");
    assert_eq!(refusal.problem, GroupProblem::SensitiveFlow);
    assert_eq!(refusal.groups, vec![id(1), id(2)]);
    // The text of a refusal is the message key only; the debug form holds the code and the ids and nothing else.
    assert_eq!(refusal.to_string(), "group-problem-sensitive-flow");
    assert_eq!(
        format!("{refusal:?}"),
        format!(
            "Refusal {{ problem: SensitiveFlow, groups: [{:?}, {:?}] }}",
            id(1),
            id(2)
        )
    );
    let params = GroupProblem::SensitiveFlow.coded();
    assert_eq!(params.params().count(), 0);
}
