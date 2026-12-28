//! Rows of the life of an invitation and of the consent of a nesting link.

use fs_groups_natives::{Consent, ConsentSide, InvitationState, Step};

#[test]
fn a_pending_invitation_moves_once_and_then_it_is_final() {
    use InvitationState::{Accepted, Declined, Expired, Pending, Revoked};
    assert_eq!(Pending.on(Step::Accept, false), Ok(Accepted));
    assert_eq!(Pending.on(Step::Decline, false), Ok(Declined));
    assert_eq!(Pending.on(Step::Revoke, false), Ok(Revoked));
    assert_eq!(Pending.on(Step::Expire, false), Ok(Expired));
    for final_state in [Accepted, Declined, Revoked, Expired] {
        let fault = final_state.on(Step::Accept, false).unwrap_err();
        assert_eq!(fault.from, final_state);
        assert!(fault.to_string().starts_with("invitation-final-"));
    }
}

#[test]
fn an_accept_after_the_time_ends_as_expired() {
    assert_eq!(
        InvitationState::Pending.on(Step::Accept, true),
        Ok(InvitationState::Expired)
    );
}

#[test]
fn the_words_are_the_words_of_the_sheet() {
    for word in ["pending", "accepted", "declined", "revoked", "expired"] {
        assert_eq!(InvitationState::of_word(word).unwrap().word(), word);
    }
    assert!(InvitationState::of_word("withdrawn").is_none());
}

#[test]
fn the_sides_that_must_decide_follow_the_group_kinds() {
    let owner = || ConsentSide::Established("owner".to_owned());
    let vote = || ConsentSide::Established("vote".to_owned());
    assert!(
        Consent::required(&ConsentSide::MadeByAdmin, &ConsentSide::MadeByAdmin)
            .required
            .is_empty()
    );
    assert_eq!(
        Consent::required(&ConsentSide::MadeByAdmin, &owner()).required,
        ["owner"]
    );
    assert_eq!(
        Consent::required(&vote(), &owner()).required,
        ["vote", "owner"]
    );
}
