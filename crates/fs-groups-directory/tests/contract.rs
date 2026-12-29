//! Rows of the directory contract: the normal form of a group and the words of the faults.

use fs_core_objects::ObjectId;
use fs_groups_directory::{DirectoryFault, DirectoryGroup};

fn id(n: u8) -> ObjectId {
    ObjectId::from_bytes([n, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

#[test]
fn two_groups_with_the_same_people_in_another_order_are_equal_after_normalising() {
    let a = DirectoryGroup {
        id: id(1),
        name: "Team".to_owned(),
        members: vec![id(3), id(2), id(3)],
        nested: vec![id(5), id(4)],
    };
    let b = DirectoryGroup {
        id: id(1),
        name: "Team".to_owned(),
        members: vec![id(2), id(3)],
        nested: vec![id(4), id(5)],
    };
    assert_eq!(a.normalised(), b.normalised());
}

#[test]
fn the_words_of_the_faults_are_stable() {
    assert_eq!(DirectoryFault::Unreachable.word(), "directory-unreachable");
    assert_eq!(DirectoryFault::Refused.word(), "directory-refused");
    assert_eq!(
        DirectoryFault::NotPossible("apply").word(),
        "directory-not-possible"
    );
    assert_eq!(
        DirectoryFault::Unmapped(vec![id(1)]).to_string(),
        "directory-unmapped"
    );
}
