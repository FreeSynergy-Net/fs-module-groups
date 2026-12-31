//! The life of an invitation and of a nesting request: only a pending one moves; only the invited person answers.
//!
//! Pattern: State tests.

mod common;

use common::{at, id, person};
use fs_group::{
    GroupProblem, Invitation, InvitationAnswer, InvitationState, NestingMode, NestingRequest,
    NestingRequestKind, NestingSide, RequestAnswer, RequestSide, RequestState, RoleRef,
};

fn invitation(expires: Option<i64>) -> Invitation {
    Invitation::pending(
        id(60),
        id(1),
        person(2),
        Some(RoleRef::manager()),
        expires.map(at),
        person(1),
        at(1),
    )
}

#[test]
fn the_invited_person_accepts_or_declines() {
    let inv = invitation(None);
    let yes = inv
        .answered_by(&person(2), InvitationAnswer::Accept, at(5))
        .expect("accepted");
    assert_eq!(
        (yes.state, yes.answered),
        (InvitationState::Accepted, Some(at(5)))
    );
    assert_eq!(yes.revision.number(), 2);
    let no = inv
        .answered_by(&person(2), InvitationAnswer::Decline, at(5))
        .expect("declined");
    assert_eq!(no.state, InvitationState::Declined);
}

#[test]
fn nobody_else_answers_and_the_state_is_not_told_to_them() {
    let inv = invitation(None);
    let gone = inv.revoked(at(3)).expect("revoked");
    assert_eq!(
        inv.answered_by(&person(3), InvitationAnswer::Accept, at(5))
            .expect_err("no"),
        GroupProblem::NotInvitee
    );
    assert_eq!(
        gone.answered_by(&person(3), InvitationAnswer::Accept, at(5))
            .expect_err("no"),
        GroupProblem::NotInvitee
    );
}

#[test]
fn only_a_pending_invitation_moves() {
    let inv = invitation(None);
    let done = inv
        .answered_by(&person(2), InvitationAnswer::Accept, at(5))
        .expect("accepted");
    assert_eq!(
        done.answered_by(&person(2), InvitationAnswer::Decline, at(6))
            .expect_err("no"),
        GroupProblem::NotPending
    );
    assert_eq!(
        done.revoked(at(6)).expect_err("no"),
        GroupProblem::NotPending
    );
    let revoked = inv.revoked(at(4)).expect("revoked");
    assert_eq!(revoked.state, InvitationState::Revoked);
    assert_eq!(
        revoked.revoked(at(5)).expect_err("no"),
        GroupProblem::NotPending
    );
}

#[test]
fn a_late_invitation_reads_as_expired_and_cannot_be_answered() {
    let inv = invitation(Some(10));
    assert_eq!(inv.state_at(at(9)), InvitationState::Pending);
    assert_eq!(inv.state_at(at(10)), InvitationState::Expired);
    assert_eq!(inv.state_at(at(11)), InvitationState::Expired);
    assert_eq!(
        inv.answered_by(&person(2), InvitationAnswer::Accept, at(11))
            .expect_err("late"),
        GroupProblem::NotPending
    );
    assert_eq!(
        inv.revoked(at(11)).expect_err("late"),
        GroupProblem::NotPending
    );
    assert_eq!(
        invitation(None).state_at(at(1_000_000)),
        InvitationState::Pending
    );
}

fn request(kind: NestingRequestKind) -> NestingRequest {
    NestingRequest {
        id: id(70),
        revision: fs_core_value::Revision::first(),
        child: id(1),
        parent: id(2),
        kind,
        asked: NestingSide::AsParent,
        state: RequestState::Pending,
        requested_by: person(1),
        requested: at(1),
        answered_by: None,
        answered: None,
    }
}

#[test]
fn a_request_is_answered_once() {
    let r = request(NestingRequestKind::Link {
        mode: NestingMode::BottomUp,
    });
    let yes = r
        .answered(person(3), RequestAnswer::Approve, at(4))
        .expect("approved");
    assert_eq!(
        (yes.state, yes.answered_by.clone()),
        (RequestState::Approved, Some(person(3)))
    );
    assert_eq!(
        yes.answered(person(3), RequestAnswer::Decline, at(5))
            .expect_err("no"),
        GroupProblem::NotPending
    );
    assert_eq!(
        yes.withdrawn(at(5)).expect_err("no"),
        GroupProblem::NotPending
    );
    assert_eq!(
        r.answered(person(3), RequestAnswer::Decline, at(4))
            .expect("declined")
            .state,
        RequestState::Declined
    );
}

#[test]
fn an_asker_withdraws_and_nobody_is_recorded() {
    let r = request(NestingRequestKind::Link {
        mode: NestingMode::Single,
    });
    let w = r.withdrawn(at(2)).expect("withdrawn");
    assert_eq!((w.state, w.answered_by), (RequestState::Withdrawn, None));
}

#[test]
fn a_request_is_seen_from_either_side() {
    let r = request(NestingRequestKind::Link {
        mode: NestingMode::BottomUp,
    });
    assert_eq!(r.asked_group(), id(2));
    assert_eq!(r.side_of(id(2)), Some(RequestSide::Incoming));
    assert_eq!(r.side_of(id(1)), Some(RequestSide::Outgoing));
    assert_eq!(r.side_of(id(9)), None);
}

#[test]
fn a_mode_request_fits_only_the_mode_it_was_made_for() {
    let kind = NestingRequestKind::ChangeMode {
        nesting: id(5),
        from: NestingMode::Single,
        to: NestingMode::BottomUp,
    };
    assert!(kind.still_fits(NestingMode::Single).is_ok());
    assert_eq!(
        kind.still_fits(NestingMode::TopDown).expect_err("changed"),
        GroupProblem::Changed
    );
    assert!(
        NestingRequestKind::Link {
            mode: NestingMode::Single
        }
        .still_fits(NestingMode::TopDown)
        .is_ok()
    );
}

#[test]
fn an_accepted_invitation_builds_the_membership_and_remembers_itself() {
    use fs_group_directory_contract::PersonKind;
    let inv = invitation(None);
    assert_eq!(
        inv.joined(id(80), PersonKind::Human, at(6))
            .expect_err("not accepted"),
        GroupProblem::NotPending
    );
    let yes = inv
        .answered_by(&person(2), InvitationAnswer::Accept, at(5))
        .expect("accepted");
    let row = yes
        .joined(id(80), PersonKind::Human, at(6))
        .expect("joined");
    assert_eq!(
        (row.from_invitation(), row.group(), row.since()),
        (Some(id(60)), id(1), at(5))
    );
    assert_eq!(row.role(), Some(&RoleRef::manager()));
    assert_eq!(
        yes.joined(id(80), PersonKind::Unknown, at(6))
            .expect_err("refused"),
        GroupProblem::AiStatusUnknown
    );
    assert_eq!(
        yes.joined(id(80), PersonKind::Ai, at(6))
            .expect_err("refused"),
        GroupProblem::AgentNotAdmin
    );
}
