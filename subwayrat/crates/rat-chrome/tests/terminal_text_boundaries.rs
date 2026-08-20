//! Terminal-text boundary checks for `rat-chrome`.
//!
//! These tests keep the shared terminal-text module the single owner of
//! grapheme-safe measurement, truncation, ellipsis, and wrapping:
//!
//! - no render module may reintroduce a private replacement helper, and
//! - Ratcore must not gain terminal-cell or renderer dependencies.

use std::fs;
use std::path::PathBuf;

/// Private helper names that must exist only inside `src/terminal_text.rs`.
const FORBIDDEN_PRIVATE_HELPERS: [&str; 3] = [
    "fn truncate_to_width",
    "fn text_width_u16",
    "fn wrap_single_line",
];

/// Dependency names that must never appear in the Ratcore manifest.
const FORBIDDEN_RATCORE_DEPENDENCIES: [&str; 6] = [
    "ratatui",
    "ratzilla",
    "unicode-width",
    "unicode-segmentation",
    "ratcn",
    "tachyonfx",
];

fn crate_dir(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn source_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    let src = crate_dir("src");
    let mut entries: Vec<PathBuf> = fs::read_dir(&src)
        .expect("src directory is readable")
        .map(|entry| entry.expect("src entry is readable").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    let overlay = src.join("overlay");
    if let Ok(sub_entries) = fs::read_dir(&overlay) {
        for path in sub_entries.map(|entry| entry.expect("overlay entry is readable").path()) {
            if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    files
}

#[test]
fn render_modules_have_no_private_replacement_helpers() {
    for path in source_files() {
        let name = path.file_name().expect("file name").to_string_lossy();
        if name == "terminal_text.rs" {
            continue;
        }
        let source =
            fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {name}: {error}"));
        for helper in FORBIDDEN_PRIVATE_HELPERS {
            assert!(
                !source.contains(helper),
                "{name} reintroduces the private helper `{helper}`; \
                 use `crate::terminal_text` instead"
            );
        }
    }
}

#[test]
fn ratcore_stays_free_of_terminal_cell_and_renderer_dependencies() {
    let manifest = fs::read_to_string(crate_dir("../../../ratcore/Cargo.toml"))
        .expect("ratcore manifest is readable");
    for dependency in FORBIDDEN_RATCORE_DEPENDENCIES {
        assert!(
            !manifest.contains(dependency),
            "ratcore must not depend on `{dependency}`; terminal text stays in Subwayrat"
        );
    }
}

#[test]
fn chrome_terminal_text_module_is_public_for_renderer_consumers() {
    // The module path itself is the public seam; a rename would break the
    // duplicate-helper boundary in one place.
    let module = rat_chrome::terminal_text::text_width("ok");
    assert_eq!(module, 2);
}
