//! Runs the rows together.
//!
//! Pattern: Contract test (rows as functions) - see the parent module.

use super::rows::{
    row_codes_stable, row_delta_only, row_foreign_kept, row_idempotent, row_not_a_human_refused,
    row_remove_unknown, row_round_trip, row_unmapped_left_out,
};
use super::support::{Row, Seed, change, expect, group_id, human, person};
use fs_group_directory_contract::{
    DirectoryError, GroupDirectory, MemberItem, PersonKind, Refusal,
};

/// Runs every row on a directory that works; returns the sentences of the broken rows.
///
/// # Errors
/// All broken rows.
pub fn run_all<D: GroupDirectory + Seed>(make: impl Fn() -> D) -> Result<(), Vec<String>> {
    let results = [
        row_codes_stable(),
        row_round_trip(&mut make()),
        row_delta_only(&mut make()),
        row_unmapped_left_out(&mut make()),
        row_foreign_kept(&mut make()),
        row_not_a_human_refused(&mut make()),
        row_remove_unknown(&mut make()),
        row_idempotent(&mut make()),
    ];
    let broken: Vec<String> = results.into_iter().filter_map(Result::err).collect();
    if broken.is_empty() {
        Ok(())
    } else {
        Err(broken)
    }
}

/// The subset for a directory that must refuse every call (`NoDirectory`): all five calls refuse with `no-directory`, none pretends.
///
/// # Errors
/// The sentence of the broken rule.
pub fn run_refusing<D: GroupDirectory>(directory: &D) -> Row {
    let group = group_id(8);
    let refusal = Some(DirectoryError::Refused(Refusal::NoDirectory));
    expect(
        directory.list().err() == refusal,
        "list did not refuse with `no-directory`",
    )?;
    expect(
        directory.read(&group).err() == refusal,
        "read did not refuse with `no-directory`",
    )?;
    expect(
        directory.remove(&group).err() == refusal,
        "remove did not refuse with `no-directory`",
    )?;
    let delta = change(group, vec![human(1)], vec![]);
    expect(
        directory.apply(&delta).err() == refusal,
        "apply did not refuse with `no-directory`",
    )?;
    let ai = change(
        group,
        vec![MemberItem::new(person(1), PersonKind::Ai)],
        vec![],
    );
    expect(
        directory.apply(&ai).err() == refusal,
        "an AI item was not refused",
    )
}
