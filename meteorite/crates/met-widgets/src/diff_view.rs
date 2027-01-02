//! Controlled renderer for caller-supplied diff hunks.
//!
//! This path never recomputes a comparison: supplied files, hunk order, text
//! and old/new coordinates are displayed exactly. Applications own provider
//! acquisition, revision admission and review authority; the component emits
//! opaque selection and marker requests.

use dioxus::prelude::*;

use crate::code_viewer::CodeLine;
use crate::code_viewer::SyntaxSpan;
use crate::code_viewer::line_segments;

const DIFF_VIEW_CLASS: &str = "met-diff-view";
const DIFF_FILE_CLASS: &str = "met-diff-file";
const DIFF_LINE_CLASS: &str = "met-diff-line";
const DIFF_LINE_ADDED_CLASS: &str = "met-diff-line--added";
const DIFF_LINE_REMOVED_CLASS: &str = "met-diff-line--removed";
const DIFF_LINE_SELECTED_CLASS: &str = "met-diff-line--selected";
const DIFF_LINE_OMITTED_CLASS: &str = "met-diff-line--omitted";
const DIFF_GUTTER_CLASS: &str = "met-diff-gutter";
const DIFF_SPLIT_CLASS: &str = "met-diff-split";
const DIFF_DIAGNOSTIC_CLASS: &str = "met-diff-diagnostic";
const DIFF_ANNOTATION_CLASS: &str = "met-diff-annotation";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffFileStatus {
    Added,
    Deleted,
    Modified,
    Renamed,
}

impl DiffFileStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Deleted => "deleted",
            Self::Modified => "modified",
            Self::Renamed => "renamed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffLineKind {
    Context,
    Added,
    Removed,
    NoNewline,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    pub old: Option<u32>,
    pub new: Option<u32>,
    pub kind: DiffLineKind,
    pub text: String,
    pub spans: Vec<SyntaxSpan>,
}

impl DiffLine {
    pub fn context(old: u32, new: u32, text: impl Into<String>) -> Self {
        Self { old: Some(old), new: Some(new), kind: DiffLineKind::Context, text: text.into(), spans: vec![] }
    }

    pub fn added(new: u32, text: impl Into<String>) -> Self {
        Self { old: None, new: Some(new), kind: DiffLineKind::Added, text: text.into(), spans: vec![] }
    }

    pub fn removed(old: u32, text: impl Into<String>) -> Self {
        Self { old: Some(old), new: None, kind: DiffLineKind::Removed, text: text.into(), spans: vec![] }
    }

    pub fn no_newline(side: Option<u32>) -> Self {
        let (old, new) = if let Some(line) = side {
            (Some(line), None)
        } else {
            (None, None)
        };
        Self { old, new, kind: DiffLineKind::NoNewline, text: String::new(), spans: vec![] }
    }

    pub fn with_spans(mut self, spans: Vec<SyntaxSpan>) -> Self {
        self.spans = spans;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffHunk {
    pub id: String,
    pub header: String,
    pub old_start: u32,
    pub new_start: u32,
    pub lines: Vec<DiffLine>,
}

impl DiffHunk {
    pub fn new(id: impl Into<String>, header: impl Into<String>, old_start: u32, new_start: u32, lines: Vec<DiffLine>) -> Self {
        Self { id: id.into(), header: header.into(), old_start, new_start, lines }
    }
}

/// Canonical mutually-exclusive body state of a [`DiffFile`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffFileBody {
    /// File is binary and no textual hunks are displayed.
    Binary,
    /// Provider did not supply displayable content for the given reason.
    Unavailable { reason: String },
    /// Textual hunks, optionally marked as truncated.
    Hunks { hunks: Vec<DiffHunk>, truncated: bool },
}

/// Borrowed view of [`DiffFileBody`] used during rendering without cloning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffFileBodyRef<'a> {
    Binary,
    Unavailable { reason: &'a str },
    Hunks { hunks: &'a [DiffHunk], truncated: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffFile {
    pub id: String,
    pub old_path: Option<String>,
    pub new_path: Option<String>,
    pub status: DiffFileStatus,
    pub hunks: Vec<DiffHunk>,
    pub binary: bool,
    pub unavailable: Option<String>,
    pub truncated: bool,
    /// Caller-owned viewed state for the mark control.
    pub viewed: bool,
    /// Caller-supplied reason the mark control is disabled.
    pub mark_disabled_reason: Option<String>,
}

impl DiffFile {
    pub fn new(id: impl Into<String>, status: DiffFileStatus) -> Self {
        Self {
            id: id.into(),
            old_path: None,
            new_path: None,
            status,
            hunks: vec![],
            binary: false,
            unavailable: None,
            truncated: false,
            viewed: false,
            mark_disabled_reason: None,
        }
    }

    pub fn with_paths(mut self, old_path: Option<&str>, new_path: Option<&str>) -> Self {
        self.old_path = old_path.map(str::to_string);
        self.new_path = new_path.map(str::to_string);
        self
    }

    pub fn with_hunks(mut self, hunks: Vec<DiffHunk>) -> Self {
        self.hunks = hunks;
        self
    }

    /// Sets the file's canonical body state, clearing conflicting legacy flags.
    pub fn with_body(mut self, body: DiffFileBody) -> Self {
        match body {
            DiffFileBody::Binary => {
                self.binary = true;
                self.unavailable = None;
                self.hunks.clear();
                self.truncated = false;
            }
            DiffFileBody::Unavailable { reason } => {
                self.binary = false;
                self.unavailable = Some(reason);
                self.hunks.clear();
                self.truncated = false;
            }
            DiffFileBody::Hunks { hunks, truncated } => {
                self.binary = false;
                self.unavailable = None;
                self.hunks = hunks;
                self.truncated = truncated;
            }
        }
        self
    }

    /// Resolves the canonical mutually-exclusive body state of this file.
    pub fn body(&self) -> DiffFileBody {
        if self.binary {
            DiffFileBody::Binary
        } else if let Some(reason) = &self.unavailable {
            DiffFileBody::Unavailable { reason: reason.clone() }
        } else {
            DiffFileBody::Hunks {
                hunks: self.hunks.clone(),
                truncated: self.truncated,
            }
        }
    }

    /// Borrows the canonical mutually-exclusive body state of this file.
    pub fn body_ref(&self) -> DiffFileBodyRef<'_> {
        if self.binary {
            DiffFileBodyRef::Binary
        } else if let Some(reason) = self.unavailable.as_deref() {
            DiffFileBodyRef::Unavailable { reason }
        } else {
            DiffFileBodyRef::Hunks {
                hunks: &self.hunks,
                truncated: self.truncated,
            }
        }
    }

    pub fn with_viewed(mut self, viewed: bool) -> Self {
        self.viewed = viewed;
        self
    }

    pub fn display_path(&self) -> &str {
        self.new_path
            .as_deref()
            .or(self.old_path.as_deref())
            .unwrap_or("(unknown path)")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DiffCompleteness {
    pub omitted_files: usize,
    pub truncated: bool,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffModel {
    pub generation: String,
    pub files: Vec<DiffFile>,
    pub completeness: DiffCompleteness,
}

impl DiffModel {
    pub fn new(generation: impl Into<String>, files: Vec<DiffFile>) -> Self {
        Self { generation: generation.into(), files, completeness: DiffCompleteness::default() }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiffMode {
    #[default]
    Unified,
    Split,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffSide {
    Old,
    New,
}

impl DiffSide {
    pub fn label(self) -> &'static str {
        match self {
            Self::Old => "old",
            Self::New => "new",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffSelection {
    pub file_id: String,
    pub side: DiffSide,
    pub line: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffAnnotation {
    pub file_id: String,
    pub side: DiffSide,
    pub line: u32,
    pub label: String,
    pub details: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffIntent {
    SelectFile { generation: String, file_id: String },
    SelectLine { generation: String, selection: DiffSelection },
    SetMode { generation: String, mode: DiffMode },
    MarkViewed { generation: String, file_id: String },
    OpenAnnotation { generation: String, file_id: String, line: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffDiagnostic {
    DuplicateFile(String),
    DuplicateHunk { file: String, hunk: String },
    MissingLineNumber { file: String, hunk: String, index: usize },
    UnexpectedLineNumber { file: String, hunk: String, index: usize },
    CoordinateMismatch { file: String, hunk: String, expected: u32, actual: u32, side: DiffSide },
}

impl DiffDiagnostic {
    pub fn message(&self) -> String {
        match self {
            Self::DuplicateFile(file) => format!("Duplicate file id: {file}"),
            Self::DuplicateHunk { file, hunk } => format!("Duplicate hunk id {hunk} in {file}"),
            Self::MissingLineNumber { file, hunk, index } => {
                format!("{file}/{hunk}: line {index} is missing its {side} coordinate", side = "supplied")
            }
            Self::UnexpectedLineNumber { file, hunk, index } => {
                format!("{file}/{hunk}: line {index} carries a coordinate its kind does not own")
            }
            Self::CoordinateMismatch { file, hunk, expected, actual, side } => {
                format!("{file}/{hunk}: expected {side} line {expected}, supplied {actual}", side = side.label())
            }
        }
    }
}

/// Validate supplied coordinates without recomputing the comparison.
pub fn validate_diff(model: &DiffModel) -> Vec<DiffDiagnostic> {
    use std::collections::BTreeSet;

    let mut diagnostics = Vec::new();
    let mut file_ids = BTreeSet::new();
    for file in &model.files {
        if !file_ids.insert(file.id.as_str()) {
            diagnostics.push(DiffDiagnostic::DuplicateFile(file.id.clone()));
        }
        let mut hunk_ids = BTreeSet::new();
        for hunk in &file.hunks {
            if !hunk_ids.insert(hunk.id.as_str()) {
                diagnostics.push(DiffDiagnostic::DuplicateHunk {
                    file: file.id.clone(),
                    hunk: hunk.id.clone(),
                });
            }
            let mut old_line = hunk.old_start;
            let mut new_line = hunk.new_start;
            for (index, line) in hunk.lines.iter().enumerate() {
                match line.kind {
                    DiffLineKind::Context => {
                        let (Some(old), Some(new)) = (line.old, line.new) else {
                            diagnostics.push(DiffDiagnostic::MissingLineNumber {
                                file: file.id.clone(),
                                hunk: hunk.id.clone(),
                                index,
                            });
                            continue;
                        };
                        if old != old_line {
                            diagnostics.push(DiffDiagnostic::CoordinateMismatch {
                                file: file.id.clone(),
                                hunk: hunk.id.clone(),
                                expected: old_line,
                                actual: old,
                                side: DiffSide::Old,
                            });
                        }
                        if new != new_line {
                            diagnostics.push(DiffDiagnostic::CoordinateMismatch {
                                file: file.id.clone(),
                                hunk: hunk.id.clone(),
                                expected: new_line,
                                actual: new,
                                side: DiffSide::New,
                            });
                        }
                        old_line = old_line.saturating_add(1);
                        new_line = new_line.saturating_add(1);
                    }
                    DiffLineKind::Removed => {
                        let Some(old) = line.old else {
                            diagnostics.push(DiffDiagnostic::MissingLineNumber {
                                file: file.id.clone(),
                                hunk: hunk.id.clone(),
                                index,
                            });
                            continue;
                        };
                        if line.new.is_some() {
                            diagnostics.push(DiffDiagnostic::UnexpectedLineNumber {
                                file: file.id.clone(),
                                hunk: hunk.id.clone(),
                                index,
                            });
                        }
                        if old != old_line {
                            diagnostics.push(DiffDiagnostic::CoordinateMismatch {
                                file: file.id.clone(),
                                hunk: hunk.id.clone(),
                                expected: old_line,
                                actual: old,
                                side: DiffSide::Old,
                            });
                        }
                        old_line = old_line.saturating_add(1);
                    }
                    DiffLineKind::Added => {
                        let Some(new) = line.new else {
                            diagnostics.push(DiffDiagnostic::MissingLineNumber {
                                file: file.id.clone(),
                                hunk: hunk.id.clone(),
                                index,
                            });
                            continue;
                        };
                        if line.old.is_some() {
                            diagnostics.push(DiffDiagnostic::UnexpectedLineNumber {
                                file: file.id.clone(),
                                hunk: hunk.id.clone(),
                                index,
                            });
                        }
                        if new != new_line {
                            diagnostics.push(DiffDiagnostic::CoordinateMismatch {
                                file: file.id.clone(),
                                hunk: hunk.id.clone(),
                                expected: new_line,
                                actual: new,
                                side: DiffSide::New,
                            });
                        }
                        new_line = new_line.saturating_add(1);
                    }
                    DiffLineKind::NoNewline => {}
                }
                let code_line = CodeLine::new(line.old.or(line.new).unwrap_or_default(), line.text.clone())
                    .with_spans(line.spans.clone());
                if line_segments(&code_line).is_err() {
                    diagnostics.push(DiffDiagnostic::MissingLineNumber {
                        file: file.id.clone(),
                        hunk: hunk.id.clone(),
                        index,
                    });
                }
            }
        }
    }
    diagnostics
}

/// One side-by-side row. Removed and added runs are paired only for display;
/// each cell retains its supplied coordinate and text.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SplitRow<'a> {
    pub old: Option<&'a DiffLine>,
    pub new: Option<&'a DiffLine>,
}

pub fn split_rows(hunk: &DiffHunk) -> Vec<SplitRow<'_>> {
    let mut rows = Vec::new();
    let mut index = 0;
    while index < hunk.lines.len() {
        let line = &hunk.lines[index];
        match line.kind {
            DiffLineKind::Context => {
                rows.push(SplitRow { old: Some(line), new: Some(line) });
                index += 1;
            }
            DiffLineKind::Removed | DiffLineKind::Added => {
                let removed_start = index;
                while index < hunk.lines.len() && hunk.lines[index].kind == DiffLineKind::Removed {
                    index += 1;
                }
                let removed = &hunk.lines[removed_start..index];
                let added_start = index;
                while index < hunk.lines.len() && hunk.lines[index].kind == DiffLineKind::Added {
                    index += 1;
                }
                let added = &hunk.lines[added_start..index];
                let count = removed.len().max(added.len());
                for pair in 0..count {
                    rows.push(SplitRow {
                        old: removed.get(pair),
                        new: added.get(pair),
                    });
                }
            }
            DiffLineKind::NoNewline => {
                rows.push(SplitRow { old: Some(line), new: Some(line) });
                index += 1;
            }
        }
    }
    rows
}

#[derive(Props, Clone, PartialEq)]
pub struct DiffViewProps {
    pub model: DiffModel,
    #[props(default)]
    pub mode: DiffMode,
    #[props(default)]
    pub selected: Option<DiffSelection>,
    #[props(default)]
    pub active_file: Option<String>,
    #[props(default)]
    pub annotations: Vec<DiffAnnotation>,
    #[props(default)]
    pub on_intent: Option<EventHandler<DiffIntent>>,
    #[props(default = "Diff".to_string())]
    pub label: String,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn DiffView(props: DiffViewProps) -> Element {
    let class = join_classes(&[DIFF_VIEW_CLASS, &props.class]);
    let diagnostics = validate_diff(&props.model);
    let model = props.model.clone();
    let generation = model.generation.clone();
    let on_intent = props.on_intent;
    let selected = props.selected.clone();
    let annotations = props.annotations.clone();
    let mode = props.mode;
    let active_file = props.active_file.clone();

    rsx! {
        section {
            class: "{class}",
            role: "region",
            "aria-label": "{props.label}",
            "data-generation": "{model.generation}",
            div { class: "met-diff-view-header",
                span { class: "met-diff-file-count", "{model.files.len()} file(s)" }
                button {
                    r#type: "button",
                    "aria-pressed": if mode == DiffMode::Unified { "true" } else { "false" },
                    onclick: {
                        let generation = generation.clone();
                        move |_| emit(on_intent, DiffIntent::SetMode { generation: generation.clone(), mode: DiffMode::Unified })
                    },
                    "Unified"
                }
                button {
                    r#type: "button",
                    "aria-pressed": if mode == DiffMode::Split { "true" } else { "false" },
                    onclick: {
                        let generation = generation.clone();
                        move |_| emit(on_intent, DiffIntent::SetMode { generation: generation.clone(), mode: DiffMode::Split })
                    },
                    "Split"
                }
            }
            nav { class: "met-diff-files", "aria-label": "Changed files",
                for file in model.files.iter() {
                    {
                        let file_id = file.id.clone();
                        let generation = generation.clone();
                        let is_active = active_file.as_deref() == Some(file.id.as_str());
                        rsx! {
                            button {
                                key: "{file.id}",
                                r#type: "button",
                                class: if is_active { "met-diff-file-tab met-selected" } else { "met-diff-file-tab" },
                                "aria-pressed": if is_active { "true" } else { "false" },
                                onclick: move |_| emit(
                                    on_intent,
                                    DiffIntent::SelectFile { generation: generation.clone(), file_id: file_id.clone() },
                                ),
                                "{file.display_path()}"
                                span { class: "met-diff-status", {file.status.label()} }
                            }
                        }
                    }
                }
            }
            if !diagnostics.is_empty() {
                div { class: "{DIFF_DIAGNOSTIC_CLASS}", role: "alert",
                    for diagnostic in diagnostics.iter() {
                        p { key: "{diagnostic.message()}", {diagnostic.message()} }
                    }
                }
            }
            if model.files.is_empty() {
                p { class: "met-diff-empty", role: "status", "No changed files" }
            }
            for file in model.files.iter() {
                {
                    let file = file.clone();
                    let generation = generation.clone();
                    let selected = selected.clone();
                    let annotations = annotations.clone();
                    let file_annotations = annotations
                        .iter()
                        .filter(|annotation| annotation.file_id == file.id)
                        .cloned()
                        .collect::<Vec<_>>();
                    let rename_label = format!(
                        "{} → {}",
                        file.old_path.as_deref().unwrap_or("?"),
                        file.new_path.as_deref().unwrap_or("?"),
                    );
                    rsx! {
                        article { key: "{file.id}", class: "{DIFF_FILE_CLASS}", "data-file-id": "{file.id}",
                            header { class: "met-diff-file-header",
                                h3 { "{file.display_path()}" }
                                span { class: "met-diff-status", {file.status.label()} }
                                if file.status == DiffFileStatus::Renamed {
                                    span { class: "met-diff-rename", "{rename_label}" }
                                }
                                if let DiffFileBodyRef::Unavailable { reason } = file.body_ref() {
                                    span { class: "met-diff-unavailable", "{reason}" }
                                }
                                button {
                                    r#type: "button",
                                    disabled: file.mark_disabled_reason.is_some(),
                                    title: file.mark_disabled_reason.clone().unwrap_or_default(),
                                    "aria-pressed": if file.viewed { "true" } else { "false" },
                                    onclick: {
                                        let generation = generation.clone();
                                        let file_id = file.id.clone();
                                        move |_| emit(
                                            on_intent,
                                            DiffIntent::MarkViewed { generation: generation.clone(), file_id: file_id.clone() },
                                        )
                                    },
                                    if file.viewed { "Viewed" } else { "Mark viewed" }
                                }
                            }
                            match file.body_ref() {
                                DiffFileBodyRef::Binary => rsx! {
                                    p { class: "met-diff-empty", role: "status", "Binary content is not displayed" }
                                },
                                DiffFileBodyRef::Unavailable { .. } => rsx! {
                                    p { class: "{DIFF_DIAGNOSTIC_CLASS}", role: "alert", "Content unavailable" }
                                },
                                DiffFileBodyRef::Hunks { hunks, .. } if hunks.is_empty() => rsx! {
                                    p { class: "met-diff-empty", role: "status", "No displayed hunks" }
                                },
                                DiffFileBodyRef::Hunks { hunks, .. } if mode == DiffMode::Split => rsx! {
                                    div { class: "{DIFF_SPLIT_CLASS}",
                                        for hunk in hunks.iter() {
                                            {
                                                let rows = split_rows(hunk);
                                                rsx! {
                                                    div { key: "{hunk.id}", class: "met-diff-hunk",
                                                        div { class: "met-diff-hunk-header", "{hunk.header}" }
                                                        for (row_index, row) in rows.iter().enumerate() {
                                                            div { key: "{hunk.id}-{row_index}", class: "met-diff-split-row",
                                                                {split_cell(row.old, DiffSide::Old, &file.id, &selected, on_intent, &generation)}
                                                                {split_cell(row.new, DiffSide::New, &file.id, &selected, on_intent, &generation)}
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                },
                                DiffFileBodyRef::Hunks { hunks, .. } => rsx! {
                                    for hunk in hunks.iter() {
                                        div { key: "{hunk.id}", class: "met-diff-hunk",
                                            div { class: "met-diff-hunk-header", "{hunk.header}" }
                                            for (line_index, line) in hunk.lines.iter().enumerate() {
                                                {
                                                    let line_number = line.old.or(line.new).unwrap_or_default();
                                                    let side = if line.old.is_some() { DiffSide::Old } else { DiffSide::New };
                                                    let selected_line = selected.as_ref().is_some_and(|selection| {
                                                        selection.file_id == file.id
                                                            && selection.side == side
                                                            && selection.line == line_number
                                                    });
                                                    let generation = generation.clone();
                                                    let file_id = file.id.clone();
                                                    let line_class = join_classes(&[
                                                        DIFF_LINE_CLASS,
                                                        diff_kind_class(line.kind),
                                                        if selected_line { DIFF_LINE_SELECTED_CLASS } else { "" },
                                                    ]);
                                                    let segments = line_segments(
                                                        &CodeLine::new(line_number, line.text.clone()).with_spans(line.spans.clone()),
                                                    );
                                                    let line_annotations = file_annotations
                                                        .iter()
                                                        .filter(|annotation| annotation.side == side && annotation.line == line_number)
                                                        .cloned()
                                                        .collect::<Vec<_>>();
                                                    rsx! {
                                                        div { key: "{hunk.id}-{line_index}", class: "{line_class}",
                                                            span { class: "{DIFF_GUTTER_CLASS}",
                                                                button {
                                                                    r#type: "button",
                                                                    class: "met-diff-gutter-number",
                                                                    disabled: line.old.is_none(),
                                                                    onclick: {
                                                                        let generation = generation.clone();
                                                                        let file_id = file_id.clone();
                                                                        move |_| emit(
                                                                            on_intent,
                                                                            DiffIntent::SelectLine {
                                                                                generation: generation.clone(),
                                                                                selection: DiffSelection { file_id: file_id.clone(), side: DiffSide::Old, line: line_number },
                                                                            },
                                                                        )
                                                                    },
                                                                    {line.old.map(|number| number.to_string()).unwrap_or_default()}
                                                                }
                                                                button {
                                                                    r#type: "button",
                                                                    class: "met-diff-gutter-number",
                                                                    disabled: line.new.is_none(),
                                                                    onclick: {
                                                                        let generation = generation.clone();
                                                                        let file_id = file_id.clone();
                                                                        move |_| emit(
                                                                            on_intent,
                                                                            DiffIntent::SelectLine {
                                                                                generation: generation.clone(),
                                                                                selection: DiffSelection { file_id: file_id.clone(), side: DiffSide::New, line: line_number },
                                                                            },
                                                                        )
                                                                    },
                                                                    {line.new.map(|number| number.to_string()).unwrap_or_default()}
                                                                }
                                                                span {
                                                                    class: "met-diff-marker",
                                                                    match line.kind {
                                                                        DiffLineKind::Added => "+",
                                                                        DiffLineKind::Removed => "-",
                                                                        DiffLineKind::NoNewline => "\\",
                                                                        DiffLineKind::Context => " ",
                                                                    }
                                                                }
                                                            }
                                                            match segments {
                                                                Ok(segments) => rsx! {
                                                                    span { class: "met-diff-line-text",
                                                                        for (segment_index, segment) in segments.iter().enumerate() {
                                                                            if let Some(class) = &segment.class {
                                                                                span { key: "{segment_index}", class: "met-code-span {class}", "{segment.text}" }
                                                                            } else {
                                                                                span { key: "{segment_index}", "{segment.text}" }
                                                                            }
                                                                        }
                                                                    }
                                                                },
                                                                Err(_) => rsx! {
                                                                    span { class: "met-diff-line-text", "{line.text}" }
                                                                    span { class: "{DIFF_DIAGNOSTIC_CLASS}", role: "alert", "Invalid highlighting" }
                                                                },
                                                            }
                                                            for (annotation_index, annotation) in line_annotations.iter().enumerate() {
                                                                button {
                                                                    key: "annotation-{annotation_index}",
                                                                    r#type: "button",
                                                                    class: "{DIFF_ANNOTATION_CLASS}",
                                                                    title: "{annotation.details}",
                                                                    onclick: {
                                                                        let generation = generation.clone();
                                                                        let file_id = file_id.clone();
                                                                        let line = line_number;
                                                                        move |_| emit(
                                                                            on_intent,
                                                                            DiffIntent::OpenAnnotation { generation: generation.clone(), file_id: file_id.clone(), line },
                                                                        )
                                                                    },
                                                                    "{annotation.label}"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                },
                            }
                            if matches!(file.body_ref(), DiffFileBodyRef::Hunks { truncated: true, .. }) || model.completeness.truncated {
                                p { class: "met-diff-truncated", role: "status", "Content is incomplete; omitted material is not reviewed" }
                            }
                        }
                    }
                }
            }
            if model.completeness.omitted_files > 0 {
                p { class: "met-diff-truncated", role: "status",
                    "{model.completeness.omitted_files} file(s) omitted from this bounded view"
                }
            }
            if let Some(note) = &model.completeness.note {
                p { class: "met-diff-note", role: "status", "{note}" }
            }
        }
    }
}

fn split_cell<'a>(
    line: Option<&'a DiffLine>,
    side: DiffSide,
    file_id: &str,
    selected: &Option<DiffSelection>,
    on_intent: Option<EventHandler<DiffIntent>>,
    generation: &str,
) -> Element {
    let Some(line) = line else {
        return rsx! { div { class: "met-diff-split-cell met-diff-line--omitted" } };
    };
    if line.kind == DiffLineKind::NoNewline {
        return rsx! { div { class: "met-diff-split-cell met-diff-line--omitted", "No newline" } };
    }
    let number = match side {
        DiffSide::Old => line.old,
        DiffSide::New => line.new,
    };
    let Some(number) = number else {
        return rsx! { div { class: "met-diff-split-cell met-diff-line--omitted" } };
    };
    let selected_line = selected
        .as_ref()
        .is_some_and(|selection| selection.file_id == file_id && selection.side == side && selection.line == number);
    let class = join_classes(&[
        "met-diff-split-cell",
        diff_kind_class(line.kind),
        if selected_line { DIFF_LINE_SELECTED_CLASS } else { "" },
    ]);
    let generation = generation.to_string();
    let file_id = file_id.to_string();
    let segments = line_segments(&CodeLine::new(number, line.text.clone()).with_spans(line.spans.clone()));
    rsx! {
        div { class: "{class}",
            button {
                r#type: "button",
                class: "met-diff-gutter-number",
                onclick: move |_| emit(
                    on_intent,
                    DiffIntent::SelectLine {
                        generation: generation.clone(),
                        selection: DiffSelection { file_id: file_id.clone(), side, line: number },
                    },
                ),
                "{number}"
            }
            match segments {
                Ok(segments) => rsx! {
                    span { class: "met-diff-line-text",
                        for (index, segment) in segments.iter().enumerate() {
                            if let Some(class) = &segment.class {
                                span { key: "{index}", class: "met-code-span {class}", "{segment.text}" }
                            } else {
                                span { key: "{index}", "{segment.text}" }
                            }
                        }
                    }
                },
                Err(_) => rsx! { span { class: "met-diff-line-text", "{line.text}" } },
            }
        }
    }
}

fn diff_kind_class(kind: DiffLineKind) -> &'static str {
    match kind {
        DiffLineKind::Added => DIFF_LINE_ADDED_CLASS,
        DiffLineKind::Removed => DIFF_LINE_REMOVED_CLASS,
        DiffLineKind::NoNewline => DIFF_LINE_OMITTED_CLASS,
        DiffLineKind::Context => "",
    }
}

fn emit(handler: Option<EventHandler<DiffIntent>>, intent: DiffIntent) {
    if let Some(handler) = handler {
        handler.call(intent);
    }
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file_with_hunk(lines: Vec<DiffLine>) -> DiffFile {
        DiffFile::new("f1", DiffFileStatus::Modified)
            .with_paths(Some("src/old.rs"), Some("src/new.rs"))
            .with_hunks(vec![DiffHunk::new("h1", "@@ -1,2 +1,2 @@", 1, 1, lines)])
    }

    fn model(lines: Vec<DiffLine>) -> DiffModel {
        DiffModel::new("gen-1", vec![file_with_hunk(lines)])
    }

    #[test]
    fn supplied_coordinates_and_paths_survive_without_recomputation() {
        let model = model(vec![
            DiffLine::context(1, 1, "same"),
            DiffLine::removed(2, "old"),
            DiffLine::added(2, "new"),
        ]);

        assert!(validate_diff(&model).is_empty());
        let file = &model.files[0];
        assert_eq!(file.old_path.as_deref(), Some("src/old.rs"));
        assert_eq!(file.new_path.as_deref(), Some("src/new.rs"));
        assert_eq!(file.hunks[0].lines[1].text, "old");
        assert_eq!(file.hunks[0].lines[2].text, "new");
    }

    #[test]
    fn wrong_coordinates_are_diagnosed() {
        let model = model(vec![
            DiffLine::context(1, 1, "same"),
            DiffLine::removed(9, "old"),
        ]);
        let diagnostics = validate_diff(&model);

        assert!(diagnostics.iter().any(|diagnostic| matches!(
            diagnostic,
            DiffDiagnostic::CoordinateMismatch { side: DiffSide::Old, actual: 9, .. }
        )));
    }

    #[test]
    fn added_line_owning_an_old_coordinate_is_diagnosed() {
        let model = model(vec![DiffLine {
            old: Some(1),
            new: Some(1),
            kind: DiffLineKind::Added,
            text: "x".into(),
            spans: vec![],
        }]);

        assert!(validate_diff(&model)
            .iter()
            .any(|diagnostic| matches!(diagnostic, DiffDiagnostic::UnexpectedLineNumber { .. })));
    }

    #[test]
    fn renamed_file_retains_both_sides() {
        let file = DiffFile::new("r", DiffFileStatus::Renamed).with_paths(Some("a.rs"), Some("b.rs"));

        assert_eq!(file.old_path.as_deref(), Some("a.rs"));
        assert_eq!(file.new_path.as_deref(), Some("b.rs"));
    }

    #[test]
    fn split_rows_pair_removed_and_added_runs_in_order() {
        let hunk = DiffHunk::new(
            "h",
            "@@",
            1,
            1,
            vec![
                DiffLine::context(1, 1, "ctx"),
                DiffLine::removed(2, "r1"),
                DiffLine::removed(3, "r2"),
                DiffLine::added(2, "a1"),
                DiffLine::context(4, 3, "tail"),
            ],
        );
        let rows = split_rows(&hunk);

        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].old.map(|line| line.text.as_str()), Some("ctx"));
        assert_eq!(rows[1].old.map(|line| line.text.as_str()), Some("r1"));
        assert_eq!(rows[1].new.map(|line| line.text.as_str()), Some("a1"));
        assert_eq!(rows[2].old.map(|line| line.text.as_str()), Some("r2"));
        assert_eq!(rows[2].new, None);
        assert_eq!(rows[3].new.map(|line| line.text.as_str()), Some("tail"));
    }

    #[test]
    fn truncation_is_explicit_and_never_implies_review() {
        let mut model = model(vec![DiffLine::context(1, 1, "x")]);
        model.completeness.truncated = true;
        model.files[0].truncated = true;

        assert!(model.files[0].truncated);
        assert!(model.completeness.truncated);
        assert!(matches!(
            model.files[0].body_ref(),
            DiffFileBodyRef::Hunks { truncated: true, .. }
        ));
    }

    #[test]
    fn diff_file_body_enum_normalizes_mutually_exclusive_states() {
        let binary = DiffFile::new("b", DiffFileStatus::Modified).with_body(DiffFileBody::Binary);
        assert_eq!(binary.body(), DiffFileBody::Binary);
        assert!(binary.binary);
        assert!(binary.unavailable.is_none());
        assert!(!binary.truncated);

        let unavailable = DiffFile::new("u", DiffFileStatus::Modified)
            .with_body(DiffFileBody::Unavailable { reason: "denied".into() });
        assert_eq!(
            unavailable.body(),
            DiffFileBody::Unavailable { reason: "denied".into() }
        );
        assert!(!unavailable.binary);

        let hunks = DiffFile::new("h", DiffFileStatus::Modified).with_body(DiffFileBody::Hunks {
            hunks: vec![DiffHunk::new("h1", "@@", 1, 1, vec![DiffLine::context(1, 1, "ok")])],
            truncated: true,
        });
        assert!(matches!(hunks.body(), DiffFileBody::Hunks { truncated: true, .. }));
    }
}
