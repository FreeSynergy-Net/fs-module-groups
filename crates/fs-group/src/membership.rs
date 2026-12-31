//! The membership of a person or a foreign account in a group.
//!
//! Pattern: Value Object + Specification - the row, and the pure rule whether it counts (an AI or an unknown account is never an
//! administrator; an AI is never a member). Leaving deletes nothing: `until` is set and the row stays.

use crate::member::Member;
use crate::problem::GroupProblem;
use crate::role::RoleRef;
use fs_core_time::Utc;
use fs_core_value::{ObjectId, PartyKind, PersonRef, Revision};
use fs_group_directory::{ForeignAccount, PersonKind};

/// Whether a stored membership counts right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InForce {
    /// It counts.
    Yes,
    /// The account is marked as an AI (after it joined, or old data): the row stays but does not count.
    NotHuman,
    /// An administrator role of an account of which nobody knows that it is a human: the row stays but does not count.
    KindUnknown,
}

impl InForce {
    /// Whether a membership with this role of an account of this kind counts. Fail closed: only a human holds an administrator role.
    #[must_use]
    pub fn of(kind: PersonKind, role: Option<&RoleRef>) -> Self {
        let admin = role.is_some_and(RoleRef::is_admin);
        match kind {
            PersonKind::Human => Self::Yes,
            PersonKind::Ai => Self::NotHuman,
            _ if admin => Self::KindUnknown,
            _ => Self::Yes,
        }
    }

    /// Whether the membership counts.
    #[must_use]
    pub const fn counts(self) -> bool {
        matches!(self, Self::Yes)
    }
}

/// A direct membership.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Membership {
    /// The id of the row.
    pub id: ObjectId,
    /// The state counter.
    pub revision: Revision,
    /// The group.
    pub group: ObjectId,
    /// Who is the member.
    pub member: Member,
    /// `None` is a plain member.
    pub role: Option<RoleRef>,
    /// Since when.
    pub since: Utc,
    /// `None` is a current member; `Some(t)` left at `t` (a former member).
    pub until: Option<Utc>,
    /// Who added the member.
    pub added_by: PersonRef,
    /// Set when the membership came from accepting an invitation.
    pub from_invitation: Option<ObjectId>,
    /// Whether the row counts.
    pub in_force: InForce,
}

impl Membership {
    /// A new current membership of a person, in its first revision.
    ///
    /// # Errors
    /// `MemberKindNotAllowed` for a group or an organisation; `AgentNotAdmin` for an AI with an administrator role; `AiNotMember` for an
    /// AI; `AiStatusUnknown` for an administrator role of an account of unknown kind.
    pub fn of_person(
        id: ObjectId,
        group: ObjectId,
        person: PersonRef,
        kind: PersonKind,
        role: Option<RoleRef>,
        since: Utc,
        added_by: PersonRef,
    ) -> Result<Self, GroupProblem> {
        if !matches!(person.kind, PartyKind::Person | PartyKind::Profile) {
            return Err(GroupProblem::MemberKindNotAllowed);
        }
        let in_force = InForce::of(kind, role.as_ref());
        let admin = role.as_ref().is_some_and(RoleRef::is_admin);
        match (in_force, admin) {
            (InForce::NotHuman, true) => return Err(GroupProblem::AgentNotAdmin),
            (InForce::NotHuman, false) => return Err(GroupProblem::AiNotMember),
            (InForce::KindUnknown, _) => return Err(GroupProblem::AiStatusUnknown),
            (InForce::Yes, _) => {}
        }
        Ok(Self::row(
            id,
            group,
            Member::Person(person),
            role,
            since,
            added_by,
        ))
    }

    /// A new current membership of a foreign directory account; it holds no role.
    #[must_use]
    pub fn of_foreign(
        id: ObjectId,
        group: ObjectId,
        account: ForeignAccount,
        since: Utc,
        added_by: PersonRef,
    ) -> Self {
        Self::row(id, group, Member::Foreign(account), None, since, added_by)
    }

    fn row(
        id: ObjectId,
        group: ObjectId,
        member: Member,
        role: Option<RoleRef>,
        since: Utc,
        added_by: PersonRef,
    ) -> Self {
        Self {
            id,
            revision: Revision::first(),
            group,
            member,
            role,
            since,
            until: None,
            added_by,
            from_invitation: None,
            in_force: InForce::Yes,
        }
    }

    /// The membership with another role, one revision higher. The same rules as for a new membership apply.
    ///
    /// # Errors
    /// `ForeignHasNoRole` for a foreign account; for a person the refusals of [`Self::of_person`] about the role and kind.
    pub fn with_role(&self, role: Option<RoleRef>, kind: PersonKind) -> Result<Self, GroupProblem> {
        if matches!(self.member, Member::Foreign(_)) && role.is_some() {
            return Err(GroupProblem::ForeignHasNoRole);
        }
        let admin = role.as_ref().is_some_and(RoleRef::is_admin);
        match InForce::of(kind, role.as_ref()) {
            InForce::NotHuman if admin => return Err(GroupProblem::AgentNotAdmin),
            InForce::NotHuman => return Err(GroupProblem::AiNotMember),
            InForce::KindUnknown => return Err(GroupProblem::AiStatusUnknown),
            InForce::Yes => {}
        }
        Ok(Self {
            role,
            revision: self.revision.next(),
            ..self.clone()
        })
    }

    /// The membership as a former one: `until` set, the row stays.
    #[must_use]
    pub fn left(&self, at: Utc) -> Self {
        Self {
            until: Some(at),
            revision: self.revision.next(),
            ..self.clone()
        }
    }

    /// The membership with `in_force` re-read for the kind the account has now (a person marked as AI after joining stays a row that
    /// does not count).
    #[must_use]
    pub fn reassessed(&self, kind: PersonKind) -> Self {
        Self {
            in_force: InForce::of(kind, self.role.as_ref()),
            ..self.clone()
        }
    }

    /// Whether the member is current (has not left).
    #[must_use]
    pub const fn is_current(&self) -> bool {
        self.until.is_none()
    }
}

/// Which memberships a list returns; the state comes from `until` and is never stored.
///
/// Pattern: Specification - a small selection rule, the same in every provider.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MemberFilter {
    /// Current members only (`until` empty); the default.
    #[default]
    Current,
    /// Former members only (`until` set).
    Former,
    /// Both.
    All,
}

impl MemberFilter {
    /// Whether the membership passes the filter.
    #[must_use]
    pub fn matches(self, membership: &Membership) -> bool {
        match self {
            Self::Current => membership.until.is_none(),
            Self::Former => membership.until.is_some(),
            Self::All => true,
        }
    }
}
