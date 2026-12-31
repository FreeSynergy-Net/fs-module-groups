//! The crate-graph row: the contract crate depends on core value crates only.
//!
//! Pattern: Contract test (rows as functions) - reads the manifest of `fs-group-directory-contract` as text (no extra crate) and fails when a
//! normal dependency is not a `fs-core-*` crate, or when a dependency is hidden in a build, target or table section.

use std::path::PathBuf;

fn manifest() -> String {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../fs-group-directory-contract/Cargo.toml");
    std::fs::read_to_string(path).expect("the manifest of fs-group-directory-contract is readable")
}

/// The names under `[dependencies]`, and the section headers that could hide another dependency.
fn scan(text: &str) -> (Vec<String>, Vec<String>) {
    let (mut names, mut odd) = (Vec::new(), Vec::new());
    let mut in_dependencies = false;
    for line in text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        if line.starts_with('[') {
            in_dependencies = line == "[dependencies]";
            if line.contains("dependencies") && !in_dependencies {
                odd.push(line.to_owned());
            }
        } else if in_dependencies {
            let name = line.split('=').next().unwrap_or(line).trim();
            names.push(name.to_owned());
        }
    }
    (names, odd)
}

#[test]
fn contract_depends_on_core_value_crates_only() {
    let (names, odd) = scan(&manifest());
    assert_ne!(
        names.len(),
        0,
        "the scan found no dependency: the row is blind"
    );
    let foreign: Vec<_> = names
        .iter()
        .filter(|n| !n.starts_with("fs-core-"))
        .collect();
    assert_eq!(foreign.len(), 0, "not a core value crate: {foreign:?}");
    assert_eq!(
        odd.len(),
        0,
        "other dependency sections are not allowed: {odd:?}"
    );
}

#[test]
fn the_row_sees_a_bad_manifest() {
    let bad = "[dependencies]\nfs-core-value = { version = \"0.4.0\" }\nserde = \"1\"\n\n[build-dependencies]\ncc = \"1\"\n";
    let (names, odd) = scan(bad);
    assert_eq!(names, ["fs-core-value", "serde"]);
    assert_eq!(odd, ["[build-dependencies]"]);
}
