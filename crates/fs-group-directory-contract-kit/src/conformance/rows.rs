//! The rows themselves, one function each.
//!
//! Pattern: Contract test (rows as functions) - see the parent module.

use super::support::{Row, Seed, change, expect, failed, group_id, human, person};
use fs_group_directory_contract::{
    DirectoryError, GroupDirectory, MemberItem, PersonKind, Refusal,
};

/// The stable codes: the strings are a promise.
///
/// # Errors
/// The sentence of the broken rule.
pub fn row_codes_stable() -> Row {
    let pairs = [
        (DirectoryError::Unreachable, "unreachable"),
        (DirectoryError::Conflict, "conflict"),
        (DirectoryError::NotAllowed, "not-allowed"),
        (DirectoryError::Corrupt, "corrupt"),
        (DirectoryError::Refused(Refusal::NotAHuman), "not-a-human"),
        (
            DirectoryError::Refused(Refusal::NoDirectory),
            "no-directory",
        ),
        (
            DirectoryError::Refused(Refusal::UnknownGroup),
            "unknown-group",
        ),
    ];
    expect(
        pairs.iter().all(|(error, code)| error.code() == *code),
        "an error code changed",
    )
}

/// Create by `apply`, then `list` and `read` give it back.
///
/// # Errors
/// The sentence of the broken rule.
pub fn row_round_trip<D: GroupDirectory + Seed>(directory: &mut D) -> Row {
    let (group, alice) = (group_id(1), person(1));
    directory.map_person(&alice);
    let applied = failed(
        "apply",
        directory.apply(&change(group, vec![human(1)], vec![])),
    )?;
    expect(
        applied.created && applied.added == [alice.clone()],
        "apply did not create and add",
    )?;
    expect(
        failed("list", directory.list())?.contains(&group),
        "list misses the group",
    )?;
    let read = failed("read", directory.read(&group))?;
    expect(
        read.members == [alice] && read.foreign.is_empty(),
        "read does not give back what was written",
    )
}

/// A member another writer removed between our read and our write is not re-added: we send only our difference.
///
/// # Errors
/// The sentence of the broken rule.
pub fn row_delta_only<D: GroupDirectory + Seed>(directory: &mut D) -> Row {
    let group = group_id(2);
    let (a, b, c) = (person(2), person(3), person(4));
    for p in [&a, &b, &c] {
        directory.map_person(p);
    }
    directory.seed_group(&group, &[a.clone(), b.clone()], &[]);
    let seen = failed("read", directory.read(&group))?;
    expect(seen.members.len() == 2, "seed was not read back")?;
    directory.remove_behind(&group, &b);
    failed(
        "apply",
        directory.apply(&change(group, vec![human(4)], vec![])),
    )?;
    let after = failed("read", directory.read(&group))?;
    expect(
        !after.members.contains(&b),
        "a member removed by another writer was re-added",
    )?;
    expect(
        after.members.contains(&a) && after.members.contains(&c),
        "the delta was not applied",
    )
}

/// A person without an account is left out and reported, the rest is written.
///
/// # Errors
/// The sentence of the broken rule.
pub fn row_unmapped_left_out<D: GroupDirectory + Seed>(directory: &mut D) -> Row {
    let group = group_id(3);
    directory.map_person(&person(5));
    let applied = failed(
        "apply",
        directory.apply(&change(group, vec![human(5), human(6)], vec![])),
    )?;
    expect(
        applied.unmapped == [person(6)],
        "the person without account is not in `unmapped`",
    )?;
    expect(
        failed("read", directory.read(&group))?.members == [person(5)],
        "the mapped person was not written",
    )
}

/// Members no person maps to come back as foreign and are never removed.
///
/// # Errors
/// The sentence of the broken rule.
pub fn row_foreign_kept<D: GroupDirectory + Seed>(directory: &mut D) -> Row {
    let group = group_id(4);
    let (a, b) = (person(7), person(8));
    directory.map_person(&a);
    directory.map_person(&b);
    directory.seed_group(&group, &[a], &["outsider"]);
    let read = failed("read", directory.read(&group))?;
    expect(
        read.foreign.iter().any(|f| f.0 == "outsider"),
        "the foreign member is not returned",
    )?;
    failed(
        "apply",
        directory.apply(&change(group, vec![human(8)], vec![human(7)])),
    )?;
    let after = failed("read", directory.read(&group))?;
    expect(
        after.foreign.iter().any(|f| f.0 == "outsider"),
        "a foreign member was removed",
    )?;
    expect(
        after.members == [b],
        "our members are wrong after the write",
    )
}

/// An AI or unknown item is refused with `not-a-human`, in add and in remove, and nothing is written.
///
/// # Errors
/// The sentence of the broken rule.
pub fn row_not_a_human_refused<D: GroupDirectory + Seed>(directory: &mut D) -> Row {
    let group = group_id(5);
    directory.map_person(&person(9));
    directory.map_person(&person(10));
    directory.seed_group(&group, &[person(9)], &[]);
    for kind in [PersonKind::Ai, PersonKind::Unknown] {
        let bad = MemberItem::new(person(10), kind);
        for delta in [
            change(group, vec![human(9), bad.clone()], vec![]),
            change(group, vec![], vec![bad]),
        ] {
            let refused =
                directory.apply(&delta) == Err(DirectoryError::Refused(Refusal::NotAHuman));
            expect(
                refused,
                "an AI or unknown item was not refused with `not-a-human`",
            )?;
        }
    }
    expect(
        failed("read", directory.read(&group))?.members == [person(9)],
        "a refused apply still wrote",
    )
}

/// Removing a group the directory does not hold is refused with `unknown-group`.
///
/// # Errors
/// The sentence of the broken rule.
pub fn row_remove_unknown<D: GroupDirectory + Seed>(directory: &mut D) -> Row {
    let refused =
        directory.remove(&group_id(200)) == Err(DirectoryError::Refused(Refusal::UnknownGroup));
    expect(
        refused,
        "remove of an unknown group was not refused with `unknown-group`",
    )?;
    let group = group_id(6);
    directory.seed_group(&group, &[], &[]);
    failed("remove", directory.remove(&group))?;
    expect(
        !failed("list", directory.list())?.contains(&group),
        "the removed group is still listed",
    )
}

/// The same change twice: the second changes nothing.
///
/// # Errors
/// The sentence of the broken rule.
pub fn row_idempotent<D: GroupDirectory + Seed>(directory: &mut D) -> Row {
    let group = group_id(7);
    directory.map_person(&person(11));
    let delta = change(group, vec![human(11)], vec![]);
    failed("first apply", directory.apply(&delta))?;
    let second = failed("second apply", directory.apply(&delta))?;
    expect(
        !second.created && second.added.is_empty() && second.removed.is_empty(),
        "the second apply changed something",
    )
}
