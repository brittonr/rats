//! Closed mounted-browser fixture for the production supplied-diff renderer.
//!
//! The fixture supplies already-computed files, hunks and coordinates. It never
//! compares text. Unified and split presentation share one caller-owned
//! selection; mode changes, line selections, annotations and viewed marks are
//! recorded as requests. A stale-generation snapshot is mounted beside the
//! current model so the fixture can reject its intents explicitly.

use dioxus::prelude::*;

use crate::DiffAnnotation;
use crate::DiffFile;
use crate::DiffFileStatus;
use crate::DiffHunk;
use crate::DiffIntent;
use crate::DiffLine;
use crate::DiffMode;
use crate::DiffModel;
use crate::DiffSelection;
use crate::DiffSide;
use crate::DiffView;

const FIXTURE_ID: &str = "mounted-diff-view.meteorite.v1";
const CURRENT_GENERATION: &str = "diff-gen-1";
const STALE_GENERATION: &str = "diff-gen-0";

/// Mounts supplied diff models over the production component.
#[component]
pub fn BrowserMountedDiffViewFixture() -> Element {
    let mut mode = use_signal(|| DiffMode::Unified);
    let mut selected = use_signal(|| None::<DiffSelection>);
    let mut active_file = use_signal(|| Some(String::from("renamed")));
    let mut last_intent = use_signal(|| String::from("none"));
    let mut select_count = use_signal(|| 0_usize);
    let mut mode_count = use_signal(|| 0_usize);
    let mut annotation_count = use_signal(|| 0_usize);
    let mut mark_request_count = use_signal(|| 0_usize);
    let mut rejected_count = use_signal(|| 0_usize);
    let mut rejected_generation = use_signal(|| String::new());

    let model = current_model();
    let stale_model = stale_model();
    let empty_model = DiffModel::new("diff-gen-empty", Vec::new());
    let malformed_model = malformed_model();
    let annotations = vec![DiffAnnotation {
        file_id: String::from("renamed"),
        side: DiffSide::Old,
        line: 1,
        label: String::from("note"),
        details: String::from("caller supplied annotation"),
    }];

    rsx! {
        section {
            id: "mounted-diff-view-runtime-fixture",
            "data-mounted-diff-view-fixture": FIXTURE_ID,
            "data-mounted-diff-view-ready": "true",
            "data-mounted-diff-view-generation": CURRENT_GENERATION,
            "data-mounted-diff-view-mode": mode_label(mode()),
            "data-mounted-diff-view-selected": selection_label(selected().as_ref()),
            "data-mounted-diff-view-active-file": active_file().unwrap_or_default(),
            "data-mounted-diff-view-last-intent": last_intent(),
            "data-mounted-diff-view-select-count": select_count(),
            "data-mounted-diff-view-mode-count": mode_count(),
            "data-mounted-diff-view-annotation-count": annotation_count(),
            "data-mounted-diff-view-mark-request-count": mark_request_count(),
            "data-mounted-diff-view-rejected-count": rejected_count(),
            "data-mounted-diff-view-rejected-generation": rejected_generation(),
            "data-mounted-diff-view-authorized-effects": "0",

            div { id: "mounted-diff-view-primary",
                DiffView {
                    model,
                    mode: mode(),
                    selected: selected(),
                    active_file: active_file(),
                    annotations,
                    label: "Mounted diff primary",
                    on_intent: move |intent| {
                        let generation = diff_intent_generation(&intent);
                        if generation != CURRENT_GENERATION {
                            rejected_count += 1;
                            rejected_generation.set(generation.clone());
                            last_intent.set(format!("rejected:{generation}"));
                            return;
                        }
                        match intent {
                            DiffIntent::SetMode { mode: next, .. } => {
                                mode_count += 1;
                                last_intent.set(format!("mode:{}", mode_label(next)));
                                mode.set(next);
                            }
                            DiffIntent::SelectLine { selection, .. } => {
                                select_count += 1;
                                last_intent.set(format!("select:{}", selection_label(Some(&selection))));
                                selected.set(Some(selection));
                            }
                            DiffIntent::SelectFile { file_id, .. } => {
                                last_intent.set(format!("file:{file_id}"));
                                active_file.set(Some(file_id));
                            }
                            DiffIntent::MarkViewed { file_id, .. } => {
                                mark_request_count += 1;
                                last_intent.set(format!("mark:{file_id}"));
                            }
                            DiffIntent::OpenAnnotation { file_id, line, .. } => {
                                annotation_count += 1;
                                last_intent.set(format!("annotation:{file_id}:{line}"));
                            }
                        }
                    },
                }
            }

            div { id: "mounted-diff-view-stale",
                DiffView {
                    model: stale_model,
                    selected: None::<DiffSelection>,
                    label: "Mounted stale diff",
                    on_intent: move |intent| {
                        let generation = diff_intent_generation(&intent);
                        rejected_count += 1;
                        rejected_generation.set(generation.clone());
                        last_intent.set(format!("rejected:{generation}"));
                    },
                }
            }

            div { id: "mounted-diff-view-empty",
                DiffView {
                    model: empty_model,
                    label: "Mounted empty diff",
                }
            }

            div { id: "mounted-diff-view-malformed",
                DiffView {
                    model: malformed_model,
                    label: "Mounted malformed diff",
                }
            }
        }
    }
}

fn current_model() -> DiffModel {
    let mut model = DiffModel::new(
        CURRENT_GENERATION,
        vec![
            DiffFile::new("added", DiffFileStatus::Added)
                .with_paths(None, Some("src/added.rs"))
                .with_hunks(vec![DiffHunk::new(
                    "hunk-added",
                    "@@ -0,0 +1,2 @@",
                    0,
                    1,
                    vec![DiffLine::added(1, "added line"), DiffLine::added(2, "second added")],
                )]),
            DiffFile::new("deleted", DiffFileStatus::Deleted)
                .with_paths(Some("src/deleted.rs"), None)
                .with_hunks(vec![DiffHunk::new(
                    "hunk-deleted",
                    "@@ -1,2 +0,0 @@",
                    1,
                    0,
                    vec![DiffLine::removed(1, "gone"), DiffLine::removed(2, "gone too")],
                )]),
            DiffFile::new("renamed", DiffFileStatus::Renamed)
                .with_paths(Some("src/old.rs"), Some("src/new.rs"))
                .with_hunks(vec![DiffHunk::new(
                    "hunk-renamed",
                    "@@ -1,4 +1,4 @@",
                    1,
                    1,
                    vec![
                        DiffLine::context(1, 1, "same"),
                        DiffLine::context(2, 2, "same two"),
                        DiffLine::context(3, 3, "unicode \u{1f980} e\u{0301}"),
                        DiffLine::context(4, 4, format!("long {}", "x".repeat(180))),
                        DiffLine::no_newline(Some(2)),
                    ],
                )]),
            binary_file(),
            truncated_file(),
            unavailable_file(),
        ],
    );
    model.completeness.omitted_files = 2;
    model.completeness.truncated = true;
    model.completeness.note = Some(String::from("bounded supplied diff"));
    model
}

fn binary_file() -> DiffFile {
    let mut file =
        DiffFile::new("binary", DiffFileStatus::Modified).with_paths(Some("img/old.png"), Some("img/new.png"));
    file.binary = true;
    file
}

fn truncated_file() -> DiffFile {
    let mut file = DiffFile::new("truncated", DiffFileStatus::Modified)
        .with_paths(Some("src/partial.rs"), Some("src/partial.rs"))
        .with_hunks(vec![DiffHunk::new(
            "hunk-truncated",
            "@@ -1,1 +1,1 @@",
            1,
            1,
            vec![DiffLine::context(1, 1, "partial")],
        )]);
    file.truncated = true;
    file
}

fn unavailable_file() -> DiffFile {
    let mut file =
        DiffFile::new("unavailable", DiffFileStatus::Modified).with_paths(Some("src/secret.rs"), Some("src/secret.rs"));
    file.unavailable = Some(String::from("provider denied content"));
    file
}

fn stale_model() -> DiffModel {
    DiffModel::new(
        STALE_GENERATION,
        vec![
            DiffFile::new("stale", DiffFileStatus::Modified)
                .with_paths(Some("src/stale.rs"), Some("src/stale.rs"))
                .with_hunks(vec![DiffHunk::new(
                    "hunk-stale",
                    "@@ -1,1 +1,1 @@",
                    1,
                    1,
                    vec![DiffLine::context(1, 1, "stale line")],
                )]),
        ],
    )
}

fn malformed_model() -> DiffModel {
    DiffModel::new(
        "diff-gen-malformed",
        vec![
            DiffFile::new("malformed", DiffFileStatus::Modified)
                .with_paths(Some("src/malformed.rs"), Some("src/malformed.rs"))
                .with_hunks(vec![DiffHunk::new(
                    "hunk-malformed",
                    "@@ -1,2 +1,2 @@",
                    1,
                    1,
                    vec![
                        DiffLine::context(1, 1, "context"),
                        DiffLine::removed(9, "wrong coordinate"),
                    ],
                )]),
        ],
    )
}

fn diff_intent_generation(intent: &DiffIntent) -> String {
    match intent {
        DiffIntent::SelectFile { generation, .. }
        | DiffIntent::SelectLine { generation, .. }
        | DiffIntent::SetMode { generation, .. }
        | DiffIntent::MarkViewed { generation, .. }
        | DiffIntent::OpenAnnotation { generation, .. } => generation.clone(),
    }
}

fn mode_label(mode: DiffMode) -> &'static str {
    match mode {
        DiffMode::Unified => "unified",
        DiffMode::Split => "split",
    }
}

fn selection_label(selection: Option<&DiffSelection>) -> String {
    match selection {
        None => String::from("none"),
        Some(selection) => format!("{}:{}:{}", selection.file_id, selection.side.label(), selection.line),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supplied_model_is_coordinate_valid() {
        assert!(crate::validate_diff(&current_model()).is_empty());
        assert!(crate::validate_diff(&stale_model()).is_empty());
        assert!(!crate::validate_diff(&malformed_model()).is_empty());
    }

    #[test]
    fn fixture_covers_added_deleted_renamed_binary_and_truncated_files() {
        let model = current_model();
        let ids = model.files.iter().map(|file| file.id.as_str()).collect::<Vec<_>>();
        assert_eq!(ids, vec!["added", "deleted", "renamed", "binary", "truncated", "unavailable"]);
        assert_eq!(model.files[2].status, DiffFileStatus::Renamed);
        assert_eq!(model.files[2].old_path.as_deref(), Some("src/old.rs"));
        assert_eq!(model.files[2].new_path.as_deref(), Some("src/new.rs"));
        assert_eq!(model.files[2].hunks[0].lines[4].kind, crate::DiffLineKind::NoNewline);
        assert!(model.files[2].hunks[0].lines[2].text.contains('\u{1f980}'));
        assert!(model.files[2].hunks[0].lines[3].text.len() > 180);
    }

    #[test]
    fn context_coordinate_is_shared_by_unified_and_split_rows() {
        let model = current_model();
        let hunk = &model.files[2].hunks[0];
        let rows = crate::split_rows(hunk);
        assert_eq!(rows[0].old.map(|line| (line.old, line.new)), Some((Some(1), Some(1))));
        assert_eq!(rows[0].new.map(|line| (line.old, line.new)), Some((Some(1), Some(1))));
    }

    #[test]
    fn stale_generation_differs_from_current_generation() {
        assert_ne!(stale_model().generation, current_model().generation);
    }
}
