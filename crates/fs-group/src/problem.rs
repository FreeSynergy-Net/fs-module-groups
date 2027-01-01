//! Why a rule of the group model says no, as stable codes.
//!
//! Pattern: Value Object + catalog (`ErrorCode`) - a plain code compared by value; the sentence belongs to the program (message key
//! `group-problem-<name>`). A released code is never renamed or reused; a new reason is appended.

use fs_core_code::{Coded, ErrorCode, message_key};
use fs_core_value::ObjectId;

/// Why a group rule refuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GroupProblem {
    /// The name is longer than the limits allow.
    NameTooLong,
    /// The kind label is longer than the limits allow.
    KindTooLong,
    /// The description is longer than the limits allow.
    DescriptionTooLong,
    /// A sensitive group is never mirrored into a directory.
    SensitiveNotMirrored,
    /// Only a person or a profile is a member; a group or an organisation as member is not built yet.
    MemberKindNotAllowed,
    /// An AI account is never a member of a group.
    AiNotMember,
    /// An AI account is never an administrator.
    AgentNotAdmin,
    /// Nobody knows whether this account is a human: it is never an administrator.
    AiStatusUnknown,
    /// A foreign directory account holds no role.
    ForeignHasNoRole,
    /// A group the tree does not know.
    UnknownGroup,
    /// A group id that is already in the tree.
    DuplicateGroup,
    /// The pair of groups already has an edge, in some mode.
    AlreadyLinked,
    /// The pair of groups has no edge.
    NotLinked,
    /// The edge would close a cycle of the member graph.
    Cycle,
    /// A chain of the member graph would be longer than the depth limit.
    TooDeep,
    /// An arc of the member graph would join a sensitive and an ordinary group.
    SensitiveFlow,
    /// The edge already has this mode.
    ModeUnchanged,
    /// Only a pending invitation or request can be answered, withdrawn or revoked.
    NotPending,
    /// Only the invited person answers an invitation.
    NotInvitee,
    /// The side asked is not the side that answers a request.
    WrongSide,
    /// The edge no longer has the mode a request was made for.
    Changed,
    /// Only an accepted invitation leads to a membership.
    InvitationNotAccepted,
    /// Only an approved request of the right kind leads to an edge or to a change of its mode.
    RequestNotApproved,
    /// The operator role is given only by the local command on the server, never by a way of this model.
    OperatorRoleNotGiven,
}

impl ErrorCode for GroupProblem {
    const PREFIX: &'static str = "group-problem-";
    const ALL: &'static [Self] = &[
        Self::NameTooLong,
        Self::KindTooLong,
        Self::DescriptionTooLong,
        Self::SensitiveNotMirrored,
        Self::MemberKindNotAllowed,
        Self::AiNotMember,
        Self::AgentNotAdmin,
        Self::AiStatusUnknown,
        Self::ForeignHasNoRole,
        Self::UnknownGroup,
        Self::DuplicateGroup,
        Self::AlreadyLinked,
        Self::NotLinked,
        Self::Cycle,
        Self::TooDeep,
        Self::SensitiveFlow,
        Self::ModeUnchanged,
        Self::NotPending,
        Self::NotInvitee,
        Self::WrongSide,
        Self::Changed,
        Self::InvitationNotAccepted,
        Self::RequestNotApproved,
        Self::OperatorRoleNotGiven,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::NameTooLong => "name-too-long",
            Self::KindTooLong => "kind-too-long",
            Self::DescriptionTooLong => "description-too-long",
            Self::SensitiveNotMirrored => "sensitive-not-mirrored",
            Self::MemberKindNotAllowed => "member-kind-not-allowed",
            Self::AiNotMember => "ai-not-member",
            Self::AgentNotAdmin => "agent-not-admin",
            Self::AiStatusUnknown => "ai-status-unknown",
            Self::ForeignHasNoRole => "foreign-has-no-role",
            Self::UnknownGroup => "unknown-group",
            Self::DuplicateGroup => "duplicate-group",
            Self::AlreadyLinked => "already-linked",
            Self::NotLinked => "not-linked",
            Self::Cycle => "cycle",
            Self::TooDeep => "too-deep",
            Self::SensitiveFlow => "sensitive-flow",
            Self::ModeUnchanged => "mode-unchanged",
            Self::NotPending => "not-pending",
            Self::NotInvitee => "not-invitee",
            Self::WrongSide => "wrong-side",
            Self::Changed => "changed",
            Self::InvitationNotAccepted => "invitation-not-accepted",
            Self::RequestNotApproved => "request-not-approved",
            Self::OperatorRoleNotGiven => "operator-role-not-given",
        }
    }
}

impl GroupProblem {
    /// The problem as a code of `fs-core-code`, without parameters.
    #[must_use]
    pub fn coded(self) -> Coded<Self> {
        Coded::new(self)
    }
}

/// The message key (`group-problem-cycle`), for logs and for the key of a program's text; never a sentence.
impl std::fmt::Display for GroupProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&message_key(*self))
    }
}

impl std::error::Error for GroupProblem {}

/// A refusal with the groups it is about: for a cycle the closed path `[u, v, ..., u]`, for a flow the two groups of the arc, for an
/// unknown or doubled group that group; empty where no group is named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The stable code.
    pub problem: GroupProblem,
    /// The groups the refusal names (never a name or a member).
    pub groups: Vec<ObjectId>,
}

impl Refusal {
    /// A refusal naming these groups.
    #[must_use]
    pub fn naming(problem: GroupProblem, groups: Vec<ObjectId>) -> Self {
        Self { problem, groups }
    }
}

impl From<GroupProblem> for Refusal {
    fn from(problem: GroupProblem) -> Self {
        Self::naming(problem, Vec::new())
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.problem.fmt(f)
    }
}

impl std::error::Error for Refusal {}
