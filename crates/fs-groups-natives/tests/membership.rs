//! A membership holds exactly one member.

use fs_groups_natives::{MembershipFault, exactly_one_member};

#[test]
fn a_person_or_a_group_is_a_member_never_both_never_none() {
    assert_eq!(exactly_one_member(true, false), Ok(()));
    assert_eq!(exactly_one_member(false, true), Ok(()));
    assert_eq!(
        exactly_one_member(false, false),
        Err(MembershipFault::NoMember)
    );
    assert_eq!(
        exactly_one_member(true, true),
        Err(MembershipFault::TwoMembers)
    );
}
