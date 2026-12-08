//! Native showcase component coverage check.
//!
//! Replaces the retired showcase-components shell rail. It extracts
//! the `#[component]` functions of the Meteorite crates, the renderable
//! Subwayrat component names, and the Iced adapter modules, then fails when a
//! name is absent from the matching showcase source. The rail is deliberately
//! textual: it needs no renderer and no external command.

use crate::checks::{Prerequisite, preflight};
use crate::output::emit_receipt;
use std::collections::BTreeSet;
use std::path::Path;

const PROFILE: &str = "showcase-coverage";
const DOCS: &str = "docs/workspace-validation.md";

const METEORITE_ROOTS: &[&str] = &[
    "meteorite/crates/met-widgets/src",
    "meteorite/crates/met-overlay/src",
    "meteorite/crates/met-table/src",
    "meteorite/crates/met-tree/src",
    "meteorite/crates/met-datepicker/src",
    "meteorite/crates/met-markdown/src",
    "meteorite/crates/met-command-palette/src",
    "meteorite/crates/met-leaderkey/src",
    "meteorite/crates/met-layout/src",
];

const MET_SHOWCASE: &str = "meteorite/crates/met-showcase/src";
const RAT_SHOWCASE: &str = "subwayrat/crates/rat-showcase/src";
const ICED_GALLERY: &str = "iced/crates/iced-showcase/src/gallery.rs";

/// Components with a dedicated example elsewhere, or that are not standalone
/// UI surfaces. Each entry keeps its reason next to it.
const MET_EXEMPTIONS: &[&str] = &[
    "BrowserAccessibilityFixture browser harness fixture, not a UI surface",
    "BrowserListboxFixture browser harness fixture, not a UI surface",
    "BrowserMountedBoardFixture browser harness fixture, not a UI surface",
    "BrowserMountedCodeViewFixture browser harness fixture, not a UI surface",
    "BrowserMountedCommandPaletteFixture browser harness fixture, not a UI surface",
    "BrowserMountedDataTableFixture browser harness fixture, not a UI surface",
    "BrowserMountedDependencyGraphFixture browser harness fixture, not a UI surface",
    "BrowserMountedDiffViewFixture browser harness fixture, not a UI surface",
    "BrowserMountedKnowledgeGraphFixture browser harness fixture, not a UI surface",
    "BrowserMountedLogViewFixture browser harness fixture, not a UI surface",
    "BrowserMountedMenuFixture browser harness fixture, not a UI surface",
    "BrowserMountedModalFixture browser harness fixture, not a UI surface",
    "BrowserMountedMotionFixture browser harness fixture, not a UI surface",
    "BrowserMountedNavigationRailFixture browser harness fixture, not a UI surface",
    "BrowserMountedRecordViewsFixture browser harness fixture, not a UI surface",
    "BrowserMountedRenderProgressFixture browser harness fixture, not a UI surface",
    "BrowserMountedRichIconFixture browser harness fixture, not a UI surface",
    "BrowserMountedTabsFixture browser harness fixture, not a UI surface",
    "BrowserMountedThemeScopeFixture browser harness fixture, not a UI surface",
    "BrowserMountedTreeFixture browser harness fixture, not a UI surface",
    "BrowserTableEditFixture browser harness fixture, not a UI surface",
    "DialogDismiss rendered by Dialog and its demo",
    "WorkspaceShellActionButton rendered by WorkspaceShellSidebar and its demo",
    "WorkspaceShellActionList rendered by WorkspaceShellSidebar and its demo",
    "WorkspaceShellDiagnosticCallout rendered by WorkspaceShellSidebar and its demo",
    "WorkspaceShellPaneCard rendered by WorkspaceShellSidebar and its demo",
    "WorkspaceShellTabRow rendered by WorkspaceShellSidebar and its demo",
    "WorkspaceShellWorkspaceSummary rendered by WorkspaceShellSidebar and its demo",
    "WorkspaceTaskStatusBadge rendered by WorkspaceShellSidebar and its demo",
    "ToastNotification rendered inside ToastContainer and its demo",
];

/// Renderable Subwayrat components that must appear in the showcase source.
const RAT_COMPONENTS: &[&str] = &[
    "ConfirmDialog",
    "InputDialog",
    "Loader",
    "Notification",
    "NotificationStackWidget",
    "ProgressBar",
    "ScrollableList",
    "SelectList",
    "Slider",
    "TabBar",
    "TextInput",
    "TreeView",
    "GridSelect",
    "DataTable",
    "Strip",
    "Tree",
    "Editor",
    "Outline",
    "Agenda",
    "CalendarGrid",
    "TimeInput",
    "RepeaterInput",
    "DiffView",
    "FuzzyFinder",
    "BacklinksPanel",
    "NodeGraphWidget",
    "LeaderMenu",
    "CaptureOverlay",
    "StreamingOutput",
];

/// Iced adapter modules that must be named by the gallery source.
const ICED_MODULES: &[&str] = &[
    "date_picker",
    "dialog",
    "listbox",
    "menu",
    "tabs",
    "time_input",
    "tree",
];

/// One missing showcase example.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Missing {
    frontend: &'static str,
    name: String,
}

/// Runs the native showcase coverage check.
pub(crate) fn run(root: &Path) -> u8 {
    let mut requirements = Vec::new();
    for path in METEORITE_ROOTS {
        requirements.push(Prerequisite::Dir(path));
    }
    requirements.push(Prerequisite::Dir(MET_SHOWCASE));
    requirements.push(Prerequisite::Dir(RAT_SHOWCASE));
    requirements.push(Prerequisite::File(ICED_GALLERY));
    if let Err(code) = preflight(
        root,
        PROFILE,
        "workspace",
        "cargo xtask check showcase-coverage",
        &requirements,
    ) {
        return code;
    }

    match validate(root) {
        Ok(missing) if missing.is_empty() => {
            println!("showcase component coverage is complete");
            emit_receipt(
                PROFILE,
                "workspace",
                "cargo xtask check showcase-coverage",
                "pass",
                "-",
                DOCS,
            );
            0
        }
        Ok(missing) => {
            for entry in &missing {
                println!("missing {} example: {}", entry.frontend, entry.name);
            }
            eprintln!("showcase component coverage failed");
            emit_receipt(
                PROFILE,
                "workspace",
                "scan showcase component sources",
                "fail",
                &format!("{} missing showcase examples", missing.len()),
                DOCS,
            );
            1
        }
        Err(error) => {
            eprintln!("showcase component coverage failed: {error}");
            emit_receipt(
                PROFILE,
                "workspace",
                "scan showcase component sources",
                "fail",
                &error,
                DOCS,
            );
            1
        }
    }
}

fn validate(root: &Path) -> Result<Vec<Missing>, String> {
    println!("== Meteorite ==");
    let mut missing = Vec::new();
    let exempt = MET_EXEMPTIONS
        .iter()
        .filter_map(|line| line.split(' ').next())
        .collect::<BTreeSet<_>>();
    let showcase = root.join(MET_SHOWCASE);
    let mut names = BTreeSet::new();
    for relative in METEORITE_ROOTS {
        names.extend(component_names(&root.join(relative))?);
    }
    for name in names {
        if exempt.contains(name.as_str()) {
            continue;
        }
        if !directory_contains_word(&showcase, name.as_bytes())? {
            missing.push(Missing {
                frontend: "meteorite",
                name,
            });
        }
    }

    println!("== Subwayrat ==");
    let showcase = root.join(RAT_SHOWCASE);
    for name in RAT_COMPONENTS {
        if !directory_contains_word(&showcase, name.as_bytes())? {
            missing.push(Missing {
                frontend: "subwayrat",
                name: (*name).to_string(),
            });
        }
    }

    println!("== Iced ==");
    let gallery = std::fs::read_to_string(root.join(ICED_GALLERY))
        .map_err(|error| format!("cannot read {ICED_GALLERY}: {error}"))?;
    for module in ICED_MODULES {
        let quoted = format!("\"{module}\"");
        if !gallery.contains(&quoted) {
            missing.push(Missing {
                frontend: "iced",
                name: (*module).to_string(),
            });
        }
    }
    missing.sort();
    Ok(missing)
}

/// Extracts `#[component]` item names from every Rust source below `root`.
fn component_names(root: &Path) -> Result<BTreeSet<String>, String> {
    let mut names = BTreeSet::new();
    let mut sources = Vec::new();
    if root.is_dir() {
        collect_sources(root, &mut sources)?;
    }
    sources.sort();
    for path in sources {
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        names.extend(component_names_in(&text));
    }
    Ok(names)
}

fn collect_sources(directory: &Path, sources: &mut Vec<std::path::PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(directory)
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read entry: {error}"))?;
        let path = entry.path();
        if path.is_dir() {
            collect_sources(&path, sources)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            sources.push(path);
        }
    }
    Ok(())
}

/// Mirrors the retired awk extractor: `#[component]` opens a window that the
/// next column-zero `pub fn Name` closes. A non-attribute, non-comment line at
/// column zero closes the window without extracting.
fn component_names_in(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut pending = false;
    for line in text.lines() {
        if line.contains("#[component]") {
            pending = true;
            continue;
        }
        if pending {
            if let Some(rest) = line.strip_prefix("pub fn ") {
                let name = rest
                    .chars()
                    .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
                    .collect::<String>();
                if !name.is_empty() {
                    names.push(name);
                }
                pending = false;
                continue;
            }
            let first = line.chars().next();
            if first.is_some_and(|character| character != ' ' && character != '\t')
                && !line.starts_with('#')
                && !line.starts_with("//")
            {
                pending = false;
            }
        }
    }
    names
}

/// Reports whether any file below `directory` contains `word` with non-word
/// boundaries, matching `grep -rqw`.
fn directory_contains_word(directory: &Path, word: &[u8]) -> Result<bool, String> {
    let mut files = Vec::new();
    if !directory.is_dir() {
        return Ok(false);
    }
    collect_files(directory, &mut files)?;
    files.sort();
    for path in files {
        let bytes = std::fs::read(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        if contains_word(&bytes, word) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn collect_files(directory: &Path, files: &mut Vec<std::path::PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(directory)
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read entry: {error}"))?;
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, files)?;
        } else if path.is_file() {
            files.push(path);
        }
    }
    Ok(())
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn contains_word(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || needle.len() > haystack.len() {
        return false;
    }
    let mut index = 0;
    while let Some(offset) = haystack[index..]
        .windows(needle.len())
        .position(|window| window == needle)
    {
        let start = index + offset;
        let end = start + needle.len();
        let before_ok = start == 0 || !is_word_byte(haystack[start - 1]);
        let after_ok = end == haystack.len() || !is_word_byte(haystack[end]);
        if before_ok && after_ok {
            return true;
        }
        index = start + 1;
        if index + needle.len() > haystack.len() {
            break;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{component_names_in, contains_word};

    #[test]
    fn extracts_a_component_item_and_nothing_else() {
        let text = "#[component]\npub fn Probe(props: ProbeProps) -> Element {\n    rsx! { div { \"probe\" } }\n}\n\nfn helper() {}\n";
        assert_eq!(component_names_in(text), vec!["Probe".to_string()]);
    }

    #[test]
    fn keeps_attributes_and_doc_comments_inside_the_window() {
        let text = "#[component]\n#[allow(non_snake_case)]\n// a docs comment\npub fn Kept() {}\n";
        assert_eq!(component_names_in(text), vec!["Kept".to_string()]);
    }

    #[test]
    fn a_non_attribute_item_at_column_zero_closes_the_window() {
        let text = "#[component]\nconst NOT_A_COMPONENT: () = ();\npub fn Skipped() {}\n";
        assert!(component_names_in(text).is_empty());
    }

    #[test]
    fn indented_public_functions_are_not_components() {
        let text = "#[component]\n    pub fn Indented() {}\npub fn Next() {}\n";
        assert_eq!(component_names_in(text), vec!["Next".to_string()]);
    }

    #[test]
    fn word_match_requires_non_word_boundaries() {
        assert!(contains_word(b"use met_widgets::TabBar;", b"TabBar"));
        assert!(!contains_word(b"TabBarExtra", b"TabBar"));
        assert!(!contains_word(b"MyTabBar", b"TabBar"));
        assert!(contains_word(b"\"tabs\"", b"\"tabs\""));
    }
}
