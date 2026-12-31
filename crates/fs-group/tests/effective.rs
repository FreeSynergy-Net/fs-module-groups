//! Effective membership over the arcs of the member graph (ported rule cases: shortest way, mixed modes, diamonds, hidden source).
//!
//! Pattern: Specification tests.

mod common;

use common::{at, id, member, person};
use fs_group::nesting::{effective_groups, effective_members};
use fs_group::{
    DepthLimit, InForce, Link, Member, Membership, NestingMode, NestingTree, Sensitivity,
};
use fs_group_directory_contract::{ForeignAccount, PersonKind};

fn tree(count: u8, links: &[(u8, u8, NestingMode)]) -> NestingTree {
    let mut t = NestingTree::new(DepthLimit::default());
    for n in 1..=count {
        t.add_group(id(n), Sensitivity::Ordinary).expect("group");
    }
    for (child, parent, mode) in links {
        t.link(id(*child), id(*parent), *mode).expect("link");
    }
    t
}

#[test]
fn bottom_up_members_count_upward_only() {
    let t = tree(2, &[(1, 2, NestingMode::BottomUp)]);
    let rows = [member(50, 1, 1), member(51, 2, 2)];
    let up = effective_members(&t, &rows, id(2));
    assert_eq!(up.len(), 2);
    let from_child = up.iter().find(|m| m.person == person(1)).expect("person 1");
    assert_eq!(from_child.direct, None);
    assert_eq!(from_child.inherited.len(), 1);
    assert_eq!(from_child.inherited[0].from, Some(id(1)));
    assert_eq!(from_child.inherited[0].via, vec![id(1), id(2)]);
    let down = effective_members(&t, &rows, id(1));
    assert_eq!(down.len(), 1, "nothing flows down in BottomUp");
}

#[test]
fn top_down_members_count_downward() {
    let t = tree(2, &[(1, 2, NestingMode::TopDown)]);
    let rows = [member(50, 2, 1)];
    assert_eq!(effective_members(&t, &rows, id(1)).len(), 1);
    assert!(
        effective_members(&t, &rows, id(2))
            .iter()
            .all(|m| m.direct.is_some())
    );
}

#[test]
fn single_edges_carry_nothing() {
    let t = tree(2, &[(1, 2, NestingMode::Single)]);
    let rows = [member(50, 1, 1)];
    assert_eq!(effective_members(&t, &rows, id(2)).len(), 0);
}

#[test]
fn a_person_counts_once_with_direct_and_inherited_origin() {
    let t = tree(2, &[(1, 2, NestingMode::BottomUp)]);
    let rows = [member(50, 1, 1), member(51, 2, 1)];
    let list = effective_members(&t, &rows, id(2));
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].direct, Some(id(51)));
    assert_eq!(list[0].inherited.len(), 1);
}

#[test]
fn the_shortest_way_is_named_in_a_diamond() {
    // 1 in 2 in 4, and 1 in 3 in 4: two ways of length 3, the same person once, one origin per source group.
    let t = tree(
        4,
        &[
            (1, 2, NestingMode::BottomUp),
            (2, 4, NestingMode::BottomUp),
            (1, 3, NestingMode::BottomUp),
            (3, 4, NestingMode::BottomUp),
        ],
    );
    let rows = [member(50, 1, 1)];
    let list = effective_members(&t, &rows, id(4));
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].inherited.len(), 1);
    assert_eq!(list[0].inherited[0].via.len(), 3);
    // Of two shortest ways the smaller group id wins: the same data always names the same way.
    assert_eq!(list[0].inherited[0].via, vec![id(1), id(2), id(4)]);
}

#[test]
fn ways_may_mix_bottom_up_and_top_down() {
    // 1 BottomUp in 2 (arc 1 -> 2); 3 TopDown under 2 means arc 2 -> 3.
    let t = tree(
        3,
        &[(1, 2, NestingMode::BottomUp), (3, 2, NestingMode::TopDown)],
    );
    let rows = [member(50, 1, 1)];
    let list = effective_members(&t, &rows, id(3));
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].inherited[0].via, vec![id(1), id(2), id(3)]);
}

#[test]
fn an_ai_row_does_not_count_and_a_former_member_does_not_count() {
    let t = tree(1, &[]);
    let ai = member(50, 1, 1).reassessed(PersonKind::Ai);
    assert_eq!(ai.in_force(), InForce::NotHuman);
    let gone = member(51, 1, 2).left(at(5));
    assert_eq!(effective_members(&t, &[ai, gone], id(1)).len(), 0);
}

#[test]
fn foreign_accounts_are_not_persons_and_not_listed() {
    let t = tree(1, &[]);
    let row = Membership::of_foreign(
        id(50),
        id(1),
        ForeignAccount("old-account".to_owned()),
        at(1),
        person(0),
    );
    assert!(matches!(row.member(), Member::Foreign(_)));
    assert_eq!(effective_members(&t, &[row], id(1)).len(), 0);
}

#[test]
fn an_unknown_group_has_no_members() {
    let t = tree(1, &[]);
    assert_eq!(effective_members(&t, &[member(50, 9, 1)], id(9)).len(), 0);
}

#[test]
fn cycles_in_old_data_end_the_search() {
    let links = vec![
        Link::new(id(1), id(2), NestingMode::BottomUp),
        Link::new(id(2), id(1), NestingMode::BottomUp),
    ];
    let groups = vec![
        (id(1), Sensitivity::Ordinary),
        (id(2), Sensitivity::Ordinary),
    ];
    let t = NestingTree::from_parts(DepthLimit::default(), groups, links);
    let rows = [member(50, 1, 1)];
    assert_eq!(effective_members(&t, &rows, id(2)).len(), 1);
    assert_eq!(effective_members(&t, &rows, id(1)).len(), 1);
    assert_eq!(effective_groups(&t, &rows, &person(1)).len(), 2);
}

#[test]
fn groups_of_a_person_with_origin() {
    let t = tree(
        3,
        &[(1, 2, NestingMode::BottomUp), (2, 3, NestingMode::BottomUp)],
    );
    let rows = [member(50, 1, 1)];
    let groups = effective_groups(&t, &rows, &person(1));
    assert_eq!(
        groups.iter().map(|g| g.group).collect::<Vec<_>>(),
        vec![id(1), id(2), id(3)]
    );
    assert_eq!(groups[0].direct, Some(id(50)));
    assert_eq!(groups[2].inherited[0].via, vec![id(1), id(2), id(3)]);
    assert_eq!(effective_groups(&t, &rows, &person(2)).len(), 0);
}

#[test]
fn a_hidden_source_shows_only_inherited() {
    let t = tree(
        3,
        &[(1, 2, NestingMode::BottomUp), (2, 3, NestingMode::BottomUp)],
    );
    let list = effective_members(&t, &[member(50, 1, 1)], id(3));
    let origin = &list[0].inherited[0];
    let all = origin.concealed(|_| true);
    assert_eq!(all, *origin);
    let source_hidden = origin.concealed(|g| *g != id(1));
    assert_eq!(source_hidden.from, None);
    assert_eq!(source_hidden.via.len(), 0);
    let middle_hidden = origin.concealed(|g| *g != id(2));
    assert_eq!(middle_hidden.from, Some(id(1)));
    assert_eq!(
        middle_hidden.via.len(),
        0,
        "the shape of the tree stays hidden"
    );
}

#[test]
fn the_walk_never_turns_a_foreign_member_into_a_membership_or_a_grant() {
    let t = tree(2, &[(1, 2, NestingMode::BottomUp)]);
    let foreign = Membership::of_foreign(
        id(50),
        id(1),
        ForeignAccount("old".to_owned()),
        at(1),
        person(0),
    );
    assert_eq!(foreign.level(), fs_group::Level::None);
    assert_eq!(
        effective_members(&t, std::slice::from_ref(&foreign), id(1)).len(),
        0
    );
    assert_eq!(
        effective_members(&t, std::slice::from_ref(&foreign), id(2)).len(),
        0
    );
}
