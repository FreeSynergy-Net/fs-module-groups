//! An edge names an approver only when an approved request of the right kind led to it (or a change of its mode).
//!
//! Pattern: State tests (the one place that builds an approval).

mod common;

use common::{at, id, person};
use fs_group::{
    GroupProblem, Nesting, NestingMode, NestingRequest, NestingRequestKind, NestingSide,
    RequestAnswer,
};

fn asked(kind: NestingRequestKind) -> NestingRequest {
    NestingRequest::pending(
        id(70),
        id(1),
        id(2),
        kind,
        NestingSide::AsParent,
        person(1),
        at(1),
    )
}

fn approved(kind: NestingRequestKind) -> NestingRequest {
    asked(kind)
        .answered(person(2), RequestAnswer::Approve, at(3))
        .expect("approved")
}

#[test]
fn an_approved_link_request_leads_to_an_edge_with_the_approver() {
    let edge = Nesting::from_request(
        id(5),
        &approved(NestingRequestKind::Link {
            mode: NestingMode::BottomUp,
        }),
        at(4),
    )
    .expect("an edge");
    assert_eq!(
        (edge.mode(), edge.linked_by(), edge.approved_by()),
        (NestingMode::BottomUp, &person(1), Some(&person(2)))
    );
    assert_eq!((edge.child(), edge.parent()), (id(1), id(2)));
}

#[test]
fn a_pending_declined_or_wrong_kind_request_leads_to_no_edge() {
    let link = NestingRequestKind::Link {
        mode: NestingMode::BottomUp,
    };
    let declined = asked(link.clone())
        .answered(person(2), RequestAnswer::Decline, at(3))
        .expect("declined");
    for r in [asked(link), declined] {
        assert_eq!(
            Nesting::from_request(id(5), &r, at(4)).expect_err("no"),
            GroupProblem::RequestNotApproved
        );
    }
    let change = approved(NestingRequestKind::ChangeMode {
        nesting: id(5),
        from: NestingMode::Single,
        to: NestingMode::BottomUp,
    });
    assert_eq!(
        Nesting::from_request(id(5), &change, at(4)).expect_err("no"),
        GroupProblem::RequestNotApproved
    );
}

#[test]
fn a_manager_of_both_sides_links_without_an_approver() {
    let edge = Nesting::by_manager(id(5), id(1), id(2), NestingMode::Single, at(1), person(1));
    assert_eq!(edge.approved_by(), None);
    let turned = edge.with_mode_by_manager(NestingMode::TopDown);
    assert_eq!(
        (turned.mode(), turned.approved_by()),
        (NestingMode::TopDown, None)
    );
}

#[test]
fn an_approved_change_request_turns_its_own_edge_once_and_names_the_approver() {
    let edge = Nesting::by_manager(id(5), id(1), id(2), NestingMode::Single, at(1), person(1));
    let change = approved(NestingRequestKind::ChangeMode {
        nesting: id(5),
        from: NestingMode::Single,
        to: NestingMode::BottomUp,
    });
    let turned = edge.with_approved_mode(&change).expect("turned");
    assert_eq!(
        (
            turned.mode(),
            turned.approved_by(),
            turned.revision().number()
        ),
        (NestingMode::BottomUp, Some(&person(2)), 2)
    );
    assert_eq!(
        turned.with_approved_mode(&change).expect_err("it changed"),
        GroupProblem::Changed
    );
    let other = Nesting::by_manager(id(6), id(1), id(2), NestingMode::Single, at(1), person(1));
    assert_eq!(
        other.with_approved_mode(&change).expect_err("another edge"),
        GroupProblem::RequestNotApproved
    );
}
