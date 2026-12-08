//! Guards the moved governance test names against renames or removal.
//!
//! The golden list in `tests/fixtures/moved-test-names.txt` was extracted from
//! the pre-move trees at `3a9c823^` (host portability), `b668372^` (renderer
//! policy), `33d2c13^` (snapshot documentation), `cc4c07c^` (fixture policy),
//! and `23efe22^` (interaction replay evidence). Every name MUST still appear
//! in `crates/rats-verify/src` after the clean cutover.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn rust_sources(directory: &Path, sources: &mut Vec<String>) {
    for entry in fs::read_dir(directory).expect("source directory is readable") {
        let path = entry.expect("source entry is readable").path();
        if path.is_dir() {
            rust_sources(&path, sources);
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("rs") {
            sources.push(fs::read_to_string(&path).expect("source file is readable"));
        }
    }
}

#[test]
fn moved_governance_test_names_are_unchanged() {
    let golden = include_str!("fixtures/moved-test-names.txt");
    let mut sources = Vec::new();
    rust_sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut sources,
    );

    let mut seen = BTreeSet::new();
    let mut missing = Vec::new();
    for name in golden
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
        assert!(
            seen.insert(name),
            "duplicate moved-test name in the golden: {name}"
        );
        let needle = format!("fn {name}(");
        if !sources.iter().any(|source| source.contains(&needle)) {
            missing.push(name);
        }
    }
    assert!(
        missing.is_empty(),
        "moved governance tests lost their names: {missing:#?}"
    );
}
