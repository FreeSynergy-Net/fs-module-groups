//! The group record and its drafts.
//!
//! Pattern: Value Object (group, draft, patch) + Specification (the field checks; limits are data handed in, not constants here).

use crate::flags::{Mirroring, Sensitivity};
use crate::nesting::NestingMode;
use crate::problem::GroupProblem;
use crate::visibility::Visibility;
use fs_core_time::Utc;
use fs_core_value::{CheckedName, Line, ObjectId, PersonRef, Prose, Revision};
use fs_group_directory_contract::PersonKind;

/// The most characters of the free fields. A default, handed in as data; a profile may hand in other limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldLimits {
    /// The longest name.
    pub name: usize,
    /// The longest kind label.
    pub kind: usize,
    /// The longest description.
    pub description: usize,
}

impl Default for FieldLimits {
    fn default() -> Self {
        Self {
            name: 200,
            kind: 200,
            description: 4000,
        }
    }
}

/// A group. Its parents and children are `Nesting` edges, its members `Membership` rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// The id of the group.
    pub(crate) id: ObjectId,
    /// The state counter.
    pub(crate) revision: Revision,
    /// The display name.
    pub(crate) name: Line,
    /// A free label of the person ("team", "club"); no logic hangs on it.
    pub(crate) kind: Option<Line>,
    /// A description.
    pub(crate) description: Option<Prose>,
    /// The mode preselected for new children; every edge has its own mode.
    pub(crate) default_mode: NestingMode,
    /// Who sees the member list.
    pub(crate) visibility: Visibility,
    /// Special category: memberships are sensitive.
    pub(crate) sensitivity: Sensitivity,
    /// Whether the group is written to a directory.
    pub(crate) mirroring: Mirroring,
    /// When it was created.
    pub(crate) created: Utc,
    /// Who created it.
    pub(crate) created_by: PersonRef,
    /// When it was last changed.
    pub(crate) updated: Utc,
}

/// The fields of a new group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupDraft {
    /// The display name.
    pub name: Line,
    /// The free label.
    pub kind: Option<Line>,
    /// The description.
    pub description: Option<Prose>,
    /// The mode preselected for new children.
    pub default_mode: NestingMode,
    /// Who sees the member list.
    pub visibility: Visibility,
    /// Special category.
    pub sensitivity: Sensitivity,
    /// Directory mirror.
    pub mirroring: Mirroring,
}

/// A change; `None` keeps the field, `Some(None)` clears an optional one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GroupPatch {
    /// A new name.
    pub name: Option<Line>,
    /// A new or cleared label.
    pub kind: Option<Option<Line>>,
    /// A new or cleared description.
    pub description: Option<Option<Prose>>,
    /// A new default mode.
    pub default_mode: Option<NestingMode>,
    /// A new visibility.
    pub visibility: Option<Visibility>,
    /// A new sensitivity. Whether the change fits the nesting is checked by the tree.
    pub sensitivity: Option<Sensitivity>,
    /// A new mirroring.
    pub mirroring: Option<Mirroring>,
}

fn too_long(text: Option<&str>, max: usize) -> bool {
    text.is_some_and(|t| t.chars().count() > max)
}

/// Every problem of a set of fields, in the order name, kind, description, mirroring; empty when the fields are fine.
fn problems(
    fields: [Option<&str>; 3],
    sensitivity: Sensitivity,
    mirroring: Mirroring,
    limits: &FieldLimits,
) -> Vec<GroupProblem> {
    let mut out = Vec::new();
    if too_long(fields[0], limits.name) {
        out.push(GroupProblem::NameTooLong);
    }
    if too_long(fields[1], limits.kind) {
        out.push(GroupProblem::KindTooLong);
    }
    if too_long(fields[2], limits.description) {
        out.push(GroupProblem::DescriptionTooLong);
    }
    if sensitivity.is_special() && mirroring.is_on() {
        out.push(GroupProblem::SensitiveNotMirrored);
    }
    out
}

impl GroupDraft {
    /// Every problem of the draft; empty when it may be created.
    #[must_use]
    pub fn problems(&self, limits: &FieldLimits) -> Vec<GroupProblem> {
        problems(
            [
                Some(self.name.as_str()),
                self.kind.as_ref().map(Line::as_str),
                self.description.as_ref().map(Prose::as_str),
            ],
            self.sensitivity,
            self.mirroring,
            limits,
        )
    }
}

impl Group {
    /// The group a checked draft makes, in its first revision.
    ///
    /// # Errors
    /// Every problem of the draft ([`GroupDraft::problems`]).
    pub fn create(
        id: ObjectId,
        draft: GroupDraft,
        created_by: PersonRef,
        now: Utc,
        limits: &FieldLimits,
    ) -> Result<Self, Vec<GroupProblem>> {
        let found = draft.problems(limits);
        if !found.is_empty() {
            return Err(found);
        }
        Ok(Self {
            id,
            revision: Revision::first(),
            name: draft.name,
            kind: draft.kind,
            description: draft.description,
            default_mode: draft.default_mode,
            visibility: draft.visibility,
            sensitivity: draft.sensitivity,
            mirroring: draft.mirroring,
            created: now,
            created_by,
            updated: now,
        })
    }

    /// The group with the patch applied, one revision higher (a patch that changes nothing still raises it).
    ///
    /// # Errors
    /// Every problem of the result ([`GroupDraft::problems`] rules); this group stays as it is.
    pub fn patched(
        &self,
        patch: GroupPatch,
        now: Utc,
        limits: &FieldLimits,
    ) -> Result<Self, Vec<GroupProblem>> {
        let next = Self {
            revision: self.revision.next(),
            name: patch.name.unwrap_or_else(|| self.name.clone()),
            kind: patch.kind.unwrap_or_else(|| self.kind.clone()),
            description: patch
                .description
                .unwrap_or_else(|| self.description.clone()),
            default_mode: patch.default_mode.unwrap_or(self.default_mode),
            visibility: patch.visibility.unwrap_or(self.visibility),
            sensitivity: patch.sensitivity.unwrap_or(self.sensitivity),
            mirroring: patch.mirroring.unwrap_or(self.mirroring),
            updated: now,
            ..self.clone()
        };
        let found = problems(
            [
                Some(next.name.as_str()),
                next.kind.as_ref().map(Line::as_str),
                next.description.as_ref().map(Prose::as_str),
            ],
            next.sensitivity,
            next.mirroring,
            limits,
        );
        if found.is_empty() {
            Ok(next)
        } else {
            Err(found)
        }
    }

    /// Whether the group is written to a directory: wanted and not sensitive.
    #[must_use]
    pub fn is_mirrored(&self) -> bool {
        self.mirroring.is_on() && !self.sensitivity.is_special()
    }

    /// Whether the group must not be shown to an asker of this kind at all (answered like an unknown group). A sensitive group is
    /// seen by a human only: an AI and an account of unknown kind never see it. Fail closed.
    #[must_use]
    pub fn hidden_from(&self, asker: PersonKind) -> bool {
        self.sensitivity.is_special() && asker != PersonKind::Human
    }
}
