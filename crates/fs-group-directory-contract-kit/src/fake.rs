//! `FakeDirectory`: an in-memory directory for the tests of the group module and of every adapter.
//!
//! Pattern: Fake (test double) - keeps groups in memory, follows the contract rules, can be told to fail the next calls, and counts
//! the writes it really did (a call that changes nothing is not a write).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};

use fs_core_value::{ObjectId, PersonRef};

use crate::conformance::Seed;
use fs_group_directory_contract::{
    Applied, DirectoryError, DirectoryGroup, ForeignAccount, GroupChange, GroupDirectory,
    MemberItem, PersonKind, Refusal,
};

#[derive(Default)]
struct Stored {
    members: BTreeMap<String, PersonRef>,
    foreign: BTreeSet<String>,
}

#[derive(Default)]
struct State {
    groups: BTreeMap<ObjectId, Stored>,
    accounts: BTreeSet<String>,
    failures: VecDeque<DirectoryError>,
    writes: usize,
}

/// An in-memory [`GroupDirectory`].
#[derive(Default)]
pub struct FakeDirectory {
    state: Mutex<State>,
}

impl FakeDirectory {
    /// An empty directory with no accounts.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The next call (any of the five) fails with this error; several calls queue up in order.
    pub fn fail_next(&self, error: DirectoryError) {
        self.lock().failures.push_back(error);
    }

    /// How many calls changed something (a create, an added or removed member, a removed group).
    #[must_use]
    pub fn writes(&self) -> usize {
        self.lock().writes
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn scripted(state: &mut State) -> Result<(), DirectoryError> {
        state.failures.pop_front().map_or(Ok(()), Err)
    }
}

fn key(person: &PersonRef) -> String {
    person.id.canonical()
}

fn refuse_non_humans(change: &GroupChange) -> Result<(), DirectoryError> {
    let all = change.add_members.iter().chain(&change.remove_members);
    if all
        .into_iter()
        .any(|item: &MemberItem| item.kind != PersonKind::Human)
    {
        return Err(DirectoryError::Refused(Refusal::NotAHuman));
    }
    Ok(())
}

impl GroupDirectory for FakeDirectory {
    fn directory_id(&self) -> String {
        "fake".to_owned()
    }

    fn list(&self) -> Result<Vec<ObjectId>, DirectoryError> {
        let mut state = self.lock();
        Self::scripted(&mut state)?;
        Ok(state.groups.keys().copied().collect())
    }

    fn read(&self, group: &ObjectId) -> Result<DirectoryGroup, DirectoryError> {
        let mut state = self.lock();
        Self::scripted(&mut state)?;
        let stored = state
            .groups
            .get(group)
            .ok_or(DirectoryError::Refused(Refusal::UnknownGroup))?;
        Ok(DirectoryGroup {
            group: *group,
            members: stored.members.values().cloned().collect(),
            foreign: stored.foreign.iter().cloned().map(ForeignAccount).collect(),
        })
    }

    fn apply(&self, change: &GroupChange) -> Result<Applied, DirectoryError> {
        let mut state = self.lock();
        Self::scripted(&mut state)?;
        refuse_non_humans(change)?;
        let mut applied = Applied::default();
        let state = &mut *state;
        let created = !state.groups.contains_key(&change.group);
        let stored = state.groups.entry(change.group).or_default();
        applied.created = created;
        let mut changed = created;
        for item in &change.add_members {
            if !state.accounts.contains(&key(&item.person)) {
                applied.unmapped.push(item.person.clone());
            } else if stored
                .members
                .insert(key(&item.person), item.person.clone())
                .is_none()
            {
                applied.added.push(item.person.clone());
                changed = true;
            }
        }
        for item in &change.remove_members {
            if !state.accounts.contains(&key(&item.person)) {
                applied.unmapped.push(item.person.clone());
            } else if stored.members.remove(&key(&item.person)).is_some() {
                applied.removed.push(item.person.clone());
                changed = true;
            }
        }
        if changed {
            state.writes += 1;
        }
        Ok(applied)
    }

    fn remove(&self, group: &ObjectId) -> Result<(), DirectoryError> {
        let mut state = self.lock();
        Self::scripted(&mut state)?;
        if state.groups.remove(group).is_none() {
            return Err(DirectoryError::Refused(Refusal::UnknownGroup));
        }
        state.writes += 1;
        Ok(())
    }
}

impl Seed for FakeDirectory {
    fn map_person(&mut self, person: &PersonRef) {
        self.lock().accounts.insert(key(person));
    }

    fn seed_group(&mut self, group: &ObjectId, members: &[PersonRef], foreign: &[&str]) {
        let mut state = self.lock();
        let stored = state.groups.entry(*group).or_default();
        for person in members {
            stored.members.insert(key(person), person.clone());
        }
        stored
            .foreign
            .extend(foreign.iter().map(|name| (*name).to_owned()));
    }

    fn remove_behind(&mut self, group: &ObjectId, person: &PersonRef) {
        if let Some(stored) = self.lock().groups.get_mut(group) {
            stored.members.remove(&key(person));
        }
    }
}
