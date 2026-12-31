//! The membership of a person or a foreign account in a group.
//!
//! Pattern: Value Object + Specification - the row, and the pure rule whether it counts (an AI or an unknown account is never an
//! administrator; an AI is never a member). Leaving deletes nothing: `until` is set and the row stays.

use crate::member::Member;
use crate::problem::GroupProblem;
use crate::role::{Level, RoleRef};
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
    /// An account of which nobody knows that it is a human: the row stays but does not count.
    KindUnknown,
}

impl InForce {
    /// Whether a membership of an account of this kind counts. Fail closed: only a human counts; an account of unknown kind counts
    /// like an AI, whatever the role (it can be added once the person facts say `Human`).
    #[must_use]
    pub const fn of(kind: PersonKind) -> Self {
        match kind {
            PersonKind::Human => Self::Yes,
            PersonKind::Ai => Self::NotHuman,
            _ => Self::KindUnknown,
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
    id: ObjectId,
    /// The state counter.
    revision: Revision,
    /// The group.
    group: ObjectId,
    /// Who is the member.
    member: Member,
    /// `None` is a plain member.
    role: Option<RoleRef>,
    /// Since when.
    since: Utc,
    /// `None` is a current member; `Some(t)` left at `t` (a former member).
    until: Option<Utc>,
    /// Who added the member.
    added_by: PersonRef,
    /// Set when the membership came from accepting an invitation.
    from_invitation: Option<ObjectId>,
    /// Whether the row counts.
    in_force: InForce,
}

impl Membership {
    /// A new current membership of a person, in its first revision.
    ///
    /// # Errors
    /// `MemberKindNotAllowed` for a group or an organisation; `AgentNotAdmin` for an AI with an administrator role; `AiNotMember` for an
    /// AI; `AiStatusUnknown` for an account of unknown kind (counts as an AI, whatever the role).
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
        Self::admitted(kind, role.as_ref())?;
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

    /// The refusal for an account of this kind with this role, `Ok` for a human. An AI is never a member (never an administrator);
    /// an account of unknown kind counts as an AI.
    fn admitted(kind: PersonKind, role: Option<&RoleRef>) -> Result<(), GroupProblem> {
        match InForce::of(kind) {
            InForce::Yes => Ok(()),
            InForce::NotHuman if role.is_some_and(RoleRef::is_admin) => {
                Err(GroupProblem::AgentNotAdmin)
            }
            InForce::NotHuman => Err(GroupProblem::AiNotMember),
            InForce::KindUnknown => Err(GroupProblem::AiStatusUnknown),
        }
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

    /// The checked change of the role: one revision higher, `in_force` re-run for the kind the account has now. The same rules as for a
    /// new membership apply (an AI or unknown account is refused).
    ///
    /// # Errors
    /// `ForeignHasNoRole` for a foreign account; for a person the refusals of [`Self::of_person`] about the role and kind.
    pub fn with_role(&self, role: Option<RoleRef>, kind: PersonKind) -> Result<Self, GroupProblem> {
        if matches!(self.member, Member::Foreign(_)) && role.is_some() {
            return Err(GroupProblem::ForeignHasNoRole);
        }
        if matches!(self.member, Member::Person(_)) {
            Self::admitted(kind, role.as_ref())?;
        }
        Ok(Self {
            role,
            in_force: InForce::of(kind),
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
            in_force: InForce::of(kind),
            ..self.clone()
        }
    }

    /// The id of the row.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }

    /// The state counter.
    #[must_use]
    pub const fn revision(&self) -> Revision {
        self.revision
    }

    /// The group.
    #[must_use]
    pub const fn group(&self) -> ObjectId {
        self.group
    }

    /// Who is the member.
    #[must_use]
    pub const fn member(&self) -> &Member {
        &self.member
    }

    /// The role; `None` is a plain member.
    #[must_use]
    pub const fn role(&self) -> Option<&RoleRef> {
        self.role.as_ref()
    }

    /// Since when.
    #[must_use]
    pub const fn since(&self) -> Utc {
        self.since
    }

    /// When the member left; `None` for a current member.
    #[must_use]
    pub const fn until(&self) -> Option<Utc> {
        self.until
    }

    /// Who added the member.
    #[must_use]
    pub const fn added_by(&self) -> &PersonRef {
        &self.added_by
    }

    /// The invitation this membership came from, if any.
    #[must_use]
    pub const fn from_invitation(&self) -> Option<ObjectId> {
        self.from_invitation
    }

    /// The membership as one that came from accepting this invitation.
    #[must_use]
    pub fn from_invitation_of(self, invitation: ObjectId) -> Self {
        Self {
            from_invitation: Some(invitation),
            ..self
        }
    }

    /// Whether the row counts.
    #[must_use]
    pub const fn in_force(&self) -> InForce {
        self.in_force
    }

    /// The level this row gives: a foreign directory account never holds a level or a right (always `Level::None`); a person gets
    /// the level of the role, `Member` without one. A row that does not count gives `Level::None`.
    #[must_use]
    pub fn level(&self) -> Level {
        match &self.member {
            Member::Foreign(_) => Level::None,
            Member::Person(_) if !self.in_force.counts() || !self.is_current() => Level::None,
            Member::Person(_) => self.role.as_ref().map_or(Level::Member, RoleRef::level),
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
