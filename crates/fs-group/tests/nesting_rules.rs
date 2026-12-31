//! The nesting rules: cycles, depth, duplicates, sensitive flow, the change of mode (ported from the library and the contract rows).
//!
//! Pattern: Specification tests - one case per rule.

mod common;

use common::id;
use fs_group::nesting::NestingEffect;
use fs_group::{DepthLimit, GroupProblem, NestingMode, NestingTree, Sensitivity};

fn tree(count: u8) -> NestingTree {
    let mut t = NestingTree::new(DepthLimit::default());
    for n in 1..=count {
        t.add_group(id(n), Sensitivity::Ordinary)
            .expect("new group");
    }
    t
}

fn problem<T: std::fmt::Debug>(
    r: Result<T, fs_group::Refusal>,
) -> (GroupProblem, Vec<fs_core_value::ObjectId>) {
    let e = r.expect_err("a refusal");
    (e.problem, e.groups)
}

#[test]
fn self_link_is_a_cycle_in_every_mode() {
    for mode in [
        NestingMode::BottomUp,
        NestingMode::TopDown,
        NestingMode::Single,
    ] {
        let mut t = tree(1);
        assert_eq!(
            problem(t.link(id(1), id(1), mode)),
            (GroupProblem::Cycle, vec![id(1), id(1)])
        );
    }
}

#[test]
fn unknown_group_is_refused_first() {
    let mut t = tree(1);
    assert_eq!(
        problem(t.link(id(1), id(9), NestingMode::BottomUp)),
        (GroupProblem::UnknownGroup, vec![id(9)])
    );
    assert_eq!(
        problem(t.link(id(9), id(1), NestingMode::BottomUp)).0,
        GroupProblem::UnknownGroup
    );
    assert_eq!(t.links().len(), 0);
}

#[test]
fn same_pair_again_is_already_linked_in_any_mode() {
    let mut t = tree(2);
    t.link(id(1), id(2), NestingMode::BottomUp).expect("link");
    assert_eq!(
        problem(t.link(id(1), id(2), NestingMode::BottomUp)).0,
        GroupProblem::AlreadyLinked
    );
    assert_eq!(
        problem(t.link(id(1), id(2), NestingMode::Single)).0,
        GroupProblem::AlreadyLinked
    );
    assert_eq!(t.links().len(), 1);
}

#[test]
fn cycle_is_refused_with_its_closed_path() {
    let mut t = tree(3);
    t.link(id(1), id(2), NestingMode::BottomUp).expect("1 in 2");
    t.link(id(2), id(3), NestingMode::BottomUp).expect("2 in 3");
    let (p, path) = problem(t.link(id(3), id(1), NestingMode::BottomUp));
    assert_eq!(p, GroupProblem::Cycle);
    assert_eq!(path.first(), path.last());
    assert_eq!(path.len(), 4);
}

#[test]
fn reverse_pair_is_a_cycle_when_both_arcs_run_against_each_other() {
    let mut t = tree(2);
    t.link(id(1), id(2), NestingMode::BottomUp).expect("1 in 2");
    assert_eq!(
        problem(t.link(id(2), id(1), NestingMode::BottomUp)).0,
        GroupProblem::Cycle
    );
}

#[test]
fn reverse_pair_with_the_same_arc_or_a_single_edge_is_allowed() {
    let mut t = tree(2);
    t.link(id(1), id(2), NestingMode::BottomUp).expect("1 in 2");
    // B under A turned round gives the same arc 1 -> 2: counted once.
    t.link(id(2), id(1), NestingMode::TopDown)
        .expect("same arc");
    let mut t = tree(2);
    t.link(id(1), id(2), NestingMode::BottomUp).expect("1 in 2");
    t.link(id(2), id(1), NestingMode::Single)
        .expect("a single edge has no arc");
}

#[test]
fn topdown_turns_the_edge_round_for_the_cycle_check() {
    let mut t = tree(2);
    t.link(id(1), id(2), NestingMode::TopDown)
        .expect("arc 2 -> 1");
    assert_eq!(
        problem(t.link(id(2), id(1), NestingMode::TopDown)).0,
        GroupProblem::Cycle
    );
}

#[test]
fn a_cycle_of_single_edges_is_allowed() {
    let mut t = tree(3);
    t.link(id(1), id(2), NestingMode::Single).expect("single");
    t.link(id(2), id(3), NestingMode::Single).expect("single");
    t.link(id(3), id(1), NestingMode::Single)
        .expect("listed in");
    assert_eq!(t.problems().len(), 0);
}

#[test]
fn diamonds_are_allowed() {
    let mut t = tree(4);
    t.link(id(1), id(2), NestingMode::BottomUp).expect("ok");
    t.link(id(1), id(3), NestingMode::BottomUp).expect("ok");
    t.link(id(2), id(4), NestingMode::BottomUp).expect("ok");
    t.link(id(3), id(4), NestingMode::BottomUp).expect("ok");
}

#[test]
fn depth_limit_counts_arcs_and_ignores_single_edges() {
    let mut t = NestingTree::new(DepthLimit::new(2));
    for n in 1..=5 {
        t.add_group(id(n), Sensitivity::Ordinary).expect("group");
    }
    t.link(id(1), id(2), NestingMode::BottomUp).expect("1 arc");
    t.link(id(2), id(3), NestingMode::BottomUp).expect("2 arcs");
    assert_eq!(
        problem(t.link(id(3), id(4), NestingMode::BottomUp)).0,
        GroupProblem::TooDeep
    );
    t.link(id(3), id(4), NestingMode::Single).expect("no arc");
    assert_eq!(t.links().len(), 3);
}

#[test]
fn the_depth_limit_can_only_be_lowered() {
    assert_eq!(DepthLimit::new(100), DepthLimit::ceiling());
    assert_eq!(DepthLimit::new(3).get(), 3);
    assert_eq!(DepthLimit::default().get(), 16);
}

#[test]
fn a_very_long_chain_does_not_overflow_the_stack() {
    let links = (1..=200_u8)
        .map(|n| fs_group::Link::new(id(n), id(n.wrapping_add(1)), NestingMode::BottomUp))
        .collect();
    let groups = (1..=201_u8)
        .map(|n| (id(n), Sensitivity::Ordinary))
        .collect();
    let t = NestingTree::from_parts(DepthLimit::default(), groups, links);
    assert_ne!(
        t.problems().len(),
        0,
        "a chain over the limit is reported, not followed forever"
    );
}

#[test]
fn sensitive_and_ordinary_groups_stay_apart_in_both_directions() {
    let mut t = tree(2);
    t.add_group(id(5), Sensitivity::Special).expect("special");
    assert_eq!(
        problem(t.link(id(1), id(5), NestingMode::BottomUp)).0,
        GroupProblem::SensitiveFlow
    );
    assert_eq!(
        problem(t.link(id(5), id(1), NestingMode::BottomUp)).0,
        GroupProblem::SensitiveFlow
    );
    assert_eq!(
        problem(t.link(id(5), id(1), NestingMode::TopDown)).0,
        GroupProblem::SensitiveFlow
    );
    t.link(id(5), id(1), NestingMode::Single)
        .expect("a single edge has no arc");
}

#[test]
fn changing_the_flag_is_refused_when_an_arc_would_join_both_kinds() {
    let mut t = tree(2);
    t.link(id(1), id(2), NestingMode::BottomUp).expect("link");
    assert_eq!(
        problem(t.set_sensitivity(id(1), Sensitivity::Special)).0,
        GroupProblem::SensitiveFlow
    );
    assert_eq!(t.sensitivity(&id(1)), Some(Sensitivity::Ordinary));
    t.set_sensitivity(id(9), Sensitivity::Special)
        .expect_err("unknown group");
}

#[test]
fn change_mode_runs_the_rules_without_the_old_link() {
    let mut t = tree(2);
    t.link(id(1), id(2), NestingMode::BottomUp).expect("link");
    t.change_mode(id(1), id(2), NestingMode::TopDown)
        .expect("turn round");
    assert_eq!(
        t.link_of(id(1), id(2)).map(|l| l.mode),
        Some(NestingMode::TopDown)
    );
    assert_eq!(
        problem(t.change_mode(id(1), id(2), NestingMode::TopDown)).0,
        GroupProblem::ModeUnchanged
    );
    assert_eq!(
        problem(t.change_mode(id(2), id(1), NestingMode::Single)).0,
        GroupProblem::NotLinked
    );
}

#[test]
fn unlink_removes_and_a_second_unlink_is_not_linked() {
    let mut t = tree(2);
    t.link(id(1), id(2), NestingMode::BottomUp).expect("link");
    t.unlink(id(1), id(2)).expect("unlink");
    assert_eq!(problem(t.unlink(id(1), id(2))).0, GroupProblem::NotLinked);
}

#[test]
fn duplicate_group_is_refused() {
    let mut t = tree(1);
    assert_eq!(
        problem(t.add_group(id(1), Sensitivity::Ordinary)).0,
        GroupProblem::DuplicateGroup
    );
}

#[test]
fn effect_has_no_names_and_does_not_touch_the_tree() {
    let mut t = tree(2);
    t.link(id(1), id(2), NestingMode::Single)
        .expect("display edge");
    let rows = [common::member(50, 1, 1), common::member(51, 1, 2)];
    let effect = t
        .effect_of(&rows, id(1), id(2), NestingMode::BottomUp)
        .expect("accepted");
    assert_eq!(
        effect,
        NestingEffect {
            mode: NestingMode::BottomUp,
            groups_affected: 1,
            persons_gained: 2,
            persons_lost: 0
        }
    );
    assert_eq!(
        t.link_of(id(1), id(2)).map(|l| l.mode),
        Some(NestingMode::Single)
    );
    let back = t.effect_of(&rows, id(1), id(2), NestingMode::Single);
    assert_eq!(
        back.expect_err("unchanged").problem,
        GroupProblem::ModeUnchanged
    );
}
