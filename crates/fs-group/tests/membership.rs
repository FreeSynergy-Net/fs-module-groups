//! The membership rules: who may be a member, role floors, leaving, filters (fail closed for an AI or an unknown account).
//!
//! Pattern: Specification tests.

mod common;

use common::{at, id, person};
use fs_core_value::{PartyKind, PersonRef};
use fs_group::{GroupProblem, InForce, Level, MemberFilter, Membership, RoleRef};
use fs_group_directory::{ForeignAccount, PersonKind};

fn join(kind: PersonKind, role: Option<RoleRef>) -> Result<Membership, GroupProblem> {
    Membership::of_person(id(50), id(1), person(1), kind, role, at(1), person(0))
}

#[test]
fn a_human_joins_plain_or_with_a_role() {
    assert!(join(PersonKind::Human, None).is_ok());
    assert!(join(PersonKind::Human, Some(RoleRef::manager())).is_ok());
    assert!(join(PersonKind::Human, Some(RoleRef::owner())).is_ok());
}

#[test]
fn an_ai_never_joins_and_is_never_an_admin() {
    assert_eq!(
        join(PersonKind::Ai, None).expect_err("refused"),
        GroupProblem::AiNotMember
    );
    assert_eq!(
        join(PersonKind::Ai, Some(RoleRef::manager())).expect_err("refused"),
        GroupProblem::AgentNotAdmin
    );
}

#[test]
fn an_unknown_kind_is_never_an_admin() {
    assert!(
        join(PersonKind::Unknown, None).is_ok(),
        "a plain member of unknown kind may stay"
    );
    assert_eq!(
        join(PersonKind::Unknown, Some(RoleRef::manager())).expect_err("refused"),
        GroupProblem::AiStatusUnknown
    );
    assert_eq!(
        join(PersonKind::Unknown, Some(RoleRef::owner())).expect_err("refused"),
        GroupProblem::AiStatusUnknown
    );
    assert_eq!(
        join(PersonKind::Unknown, Some(RoleRef::operator())).expect_err("refused"),
        GroupProblem::AiStatusUnknown
    );
}

#[test]
fn only_a_person_or_a_profile_is_a_member() {
    for kind in [PartyKind::Group, PartyKind::Organization] {
        let who = PersonRef { kind, ..person(1) };
        let r = Membership::of_person(
            id(50),
            id(1),
            who,
            PersonKind::Human,
            None,
            at(1),
            person(0),
        );
        assert_eq!(r.expect_err("refused"), GroupProblem::MemberKindNotAllowed);
    }
    let profile = PersonRef {
        kind: PartyKind::Profile,
        ..person(1)
    };
    assert!(
        Membership::of_person(
            id(50),
            id(1),
            profile,
            PersonKind::Unknown,
            None,
            at(1),
            person(0)
        )
        .is_ok()
    );
}

#[test]
fn a_foreign_account_holds_no_role() {
    let row = Membership::of_foreign(
        id(50),
        id(1),
        ForeignAccount("x".to_owned()),
        at(1),
        person(0),
    );
    assert_eq!(row.role, None);
    assert_eq!(
        row.with_role(Some(RoleRef::manager()), PersonKind::Human)
            .expect_err("refused"),
        GroupProblem::ForeignHasNoRole
    );
}

#[test]
fn changing_the_role_keeps_the_floors() {
    let row = join(PersonKind::Human, None).expect("joined");
    let managed = row
        .with_role(Some(RoleRef::manager()), PersonKind::Human)
        .expect("a human may manage");
    assert_eq!(managed.revision.number(), row.revision.number() + 1);
    assert_eq!(
        row.with_role(Some(RoleRef::manager()), PersonKind::Unknown)
            .expect_err("refused"),
        GroupProblem::AiStatusUnknown
    );
    assert_eq!(
        row.with_role(Some(RoleRef::manager()), PersonKind::Ai)
            .expect_err("refused"),
        GroupProblem::AgentNotAdmin
    );
}

#[test]
fn a_person_marked_as_ai_later_stays_but_does_not_count() {
    let row = join(PersonKind::Human, Some(RoleRef::manager())).expect("joined");
    assert!(row.in_force.counts());
    assert_eq!(row.reassessed(PersonKind::Ai).in_force, InForce::NotHuman);
    assert_eq!(
        row.reassessed(PersonKind::Unknown).in_force,
        InForce::KindUnknown
    );
    let plain = join(PersonKind::Human, None).expect("joined");
    assert_eq!(plain.reassessed(PersonKind::Unknown).in_force, InForce::Yes);
}

#[test]
fn leaving_deletes_nothing_and_the_filter_reads_until() {
    let row = join(PersonKind::Human, None).expect("joined");
    let gone = row.left(at(9));
    assert_eq!(gone.until, Some(at(9)));
    assert!(row.is_current() && !gone.is_current());
    assert!(MemberFilter::Current.matches(&row) && !MemberFilter::Current.matches(&gone));
    assert!(!MemberFilter::Former.matches(&row) && MemberFilter::Former.matches(&gone));
    assert!(MemberFilter::All.matches(&row) && MemberFilter::All.matches(&gone));
    assert_eq!(MemberFilter::default(), MemberFilter::Current);
}

#[test]
fn roles_give_levels_and_unknown_roles_give_member() {
    assert!(
        Level::Owner > Level::Manager
            && Level::Manager > Level::Member
            && Level::Member > Level::None
    );
    assert_eq!(RoleRef::owner().level(), Level::Owner);
    assert_eq!(RoleRef::manager().level(), Level::Manager);
    assert_eq!(RoleRef::operator().level(), Level::Manager);
    let other = RoleRef::new(
        fs_core_value::Reference::parse("https://example.org/roles/treasurer").expect("reference"),
    );
    assert_eq!(other.level(), Level::Member);
    assert!(!other.is_admin() && RoleRef::owner().is_admin());
}
