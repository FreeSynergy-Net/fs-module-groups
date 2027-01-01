//! Two guards: the operator role is never given by a way of this model, and a tree loaded from stored state never lets a member pass
//! an old link between a sensitive and an ordinary group or to a group the tree does not know.
//!
//! Pattern: Specification tests (each guard has a control that shows the row can fail).

mod common;

use common::{at, id, member, person};
use fs_group::nesting::{effective_groups, effective_members};
use fs_group::{
    DepthLimit, GroupProblem, Invitation, InvitationAnswer, Link, Membership, NestingMode,
    NestingTree, RoleRef, Sensitivity,
};
use fs_group_directory_contract::PersonKind;

fn with_role(role: Option<RoleRef>) -> Result<Membership, GroupProblem> {
    Membership::of_person(
        id(50),
        id(1),
        person(1),
        PersonKind::Human,
        role,
        at(1),
        person(0),
    )
}

#[test]
fn the_operator_role_is_refused_in_the_three_ways_to_a_membership() {
    assert!(with_role(Some(RoleRef::manager())).is_ok(), "control");
    assert_eq!(
        with_role(Some(RoleRef::operator())).expect_err("no"),
        GroupProblem::OperatorRoleNotGiven
    );
    let plain = with_role(None).expect("plain");
    assert_eq!(
        plain
            .with_role(Some(RoleRef::operator()), PersonKind::Human)
            .expect_err("no"),
        GroupProblem::OperatorRoleNotGiven
    );
    let invite = |role: RoleRef| {
        Invitation::pending(id(60), id(1), person(2), Some(role), None, person(1), at(1))
            .answered_by(&person(2), InvitationAnswer::Accept, at(2))
            .expect("accepted")
    };
    assert!(
        invite(RoleRef::manager())
            .joined(id(51), PersonKind::Human, at(3))
            .is_ok(),
        "control"
    );
    assert_eq!(
        invite(RoleRef::operator())
            .joined(id(51), PersonKind::Human, at(3))
            .expect_err("no"),
        GroupProblem::OperatorRoleNotGiven
    );
}

fn loaded(groups: &[(u8, Sensitivity)], links: &[(u8, u8)]) -> NestingTree {
    NestingTree::from_parts(
        DepthLimit::default(),
        groups.iter().map(|(n, s)| (id(*n), *s)).collect(),
        links
            .iter()
            .map(|(c, p)| Link::new(id(*c), id(*p), NestingMode::BottomUp))
            .collect(),
    )
}

#[test]
fn an_old_link_across_sensitivity_or_outside_the_tree_makes_nobody_effective() {
    let rows = [member(50, 1, 1)];
    let same = loaded(
        &[(1, Sensitivity::Ordinary), (2, Sensitivity::Ordinary)],
        &[(1, 2)],
    );
    assert_eq!(effective_members(&same, &rows, id(2)).len(), 1, "control");
    assert_eq!(
        effective_groups(&same, &rows, &person(1)).len(),
        2,
        "control"
    );

    let across = loaded(
        &[(1, Sensitivity::Special), (2, Sensitivity::Ordinary)],
        &[(1, 2)],
    );
    assert_eq!(effective_members(&across, &rows, id(2)).len(), 0);
    assert_eq!(effective_groups(&across, &rows, &person(1)).len(), 1);

    let outside = loaded(
        &[(1, Sensitivity::Ordinary), (2, Sensitivity::Ordinary)],
        &[(1, 9)],
    );
    assert_eq!(effective_members(&outside, &rows, id(2)).len(), 0);
    assert_eq!(effective_groups(&outside, &rows, &person(1)).len(), 1);
}
