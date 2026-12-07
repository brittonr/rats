//! Controlled read-only code viewer for supplied text and syntax spans.
//!
//! The application supplies an opaque generation and immutable lines. The
//! renderer never reads files, fetches URLs, parses grammars or edits text. It
//! validates supplied spans and emits typed selection/copy/download intents.

use dioxus::prelude::*;

const CODE_VIEWER_CLASS: &str = "met-code-viewer";
const CODE_VIEWER_WRAP_CLASS: &str = "met-code-viewer--wrap";
const CODE_LINE_CLASS: &str = "met-code-line";
const CODE_LINE_SELECTED_CLASS: &str = "met-code-line--selected";
const CODE_LINE_NUMBER_CLASS: &str = "met-code-line-number";
const CODE_LINE_TEXT_CLASS: &str = "met-code-line-text";
const CODE_SPAN_CLASS: &str = "met-code-span";
const CODE_DIAGNOSTIC_CLASS: &str = "met-code-diagnostic";
const CODE_NOTICE_CLASS: &str = "met-code-notice";

/// A syntax span in byte offsets within one supplied line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxSpan {
    pub start: usize,
    pub end: usize,
    pub class: String,
}

impl SyntaxSpan {
    pub fn new(start: usize, end: usize, class: impl Into<String>) -> Self {
        Self { start, end, class: class.into() }
    }
}

/// One supplied line. `number` is the caller's coordinate, not an index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeLine {
    pub number: u32,
    pub text: String,
    pub spans: Vec<SyntaxSpan>,
}

impl CodeLine {
    pub fn new(number: u32, text: impl Into<String>) -> Self {
        Self { number, text: text.into(), spans: Vec::new() }
    }

    pub fn with_spans(mut self, spans: Vec<SyntaxSpan>) -> Self {
        self.spans = spans;
        self
    }
}

/// Explicit content availability. Empty and binary are not text states, and an
/// unavailable document never becomes invented line content.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum CodeContentState {
    #[default]
    Text,
    Empty,
    Binary,
    Unavailable(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeDocument {
    /// Opaque caller identity. Intents carry it so a stale generation cannot
    /// select a line in a replacement document.
    pub generation: String,
    pub language: Option<String>,
    pub lines: Vec<CodeLine>,
    pub state: CodeContentState,
    /// Preserves the supplied final-newline state.
    pub ends_with_newline: bool,
    /// Number of lines omitted by the caller's bound.
    pub truncated_lines: usize,
}

impl CodeDocument {
    pub fn new(generation: impl Into<String>, lines: Vec<CodeLine>) -> Self {
        Self {
            generation: generation.into(),
            language: None,
            lines,
            state: CodeContentState::Text,
            ends_with_newline: false,
            truncated_lines: 0,
        }
    }

    pub fn with_state(mut self, state: CodeContentState) -> Self {
        self.state = state;
        self
    }

    pub fn with_language(mut self, language: impl Into<String>) -> Self {
        self.language = Some(language.into());
        self
    }

    pub fn with_final_newline(mut self, ends_with_newline: bool) -> Self {
        self.ends_with_newline = ends_with_newline;
        self
    }

    pub fn with_truncated_lines(mut self, truncated_lines: usize) -> Self {
        self.truncated_lines = truncated_lines;
        self
    }

    pub fn line(&self, number: u32) -> Option<&CodeLine> {
        self.lines.iter().find(|line| line.number == number)
    }

    fn line_position(&self, number: u32) -> Option<usize> {
        self.lines.iter().position(|line| line.number == number)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpanDiagnostic {
    Reversed { line: u32, start: usize, end: usize },
    OutOfBounds { line: u32, start: usize, end: usize },
    NotCharBoundary { line: u32, offset: usize },
    OutOfOrder { line: u32, previous_end: usize, start: usize },
}

impl SpanDiagnostic {
    pub fn message(&self) -> String {
        match self {
            Self::Reversed { line, start, end } => format!("Line {line}: span {start}..{end} is reversed"),
            Self::OutOfBounds { line, start, end } => format!("Line {line}: span {start}..{end} exceeds the line"),
            Self::NotCharBoundary { line, offset } => {
                format!("Line {line}: offset {offset} splits a character")
            }
            Self::OutOfOrder { line, previous_end, start } => {
                format!("Line {line}: span starts at {start} before the previous span ends at {previous_end}")
            }
        }
    }
}

/// A validated render segment. Concatenating every segment's text equals the
/// supplied line exactly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeSegment {
    pub text: String,
    pub class: Option<String>,
}

/// Validate and segment a line. Any malformed span rejects the whole
/// highlighting for that line; the caller renders plain text instead of an
/// approximate span.
pub fn line_segments(line: &CodeLine) -> Result<Vec<CodeSegment>, Vec<SpanDiagnostic>> {
    let mut diagnostics = Vec::new();
    let mut previous_end = 0;
    for span in &line.spans {
        if span.start > span.end {
            diagnostics.push(SpanDiagnostic::Reversed { line: line.number, start: span.start, end: span.end });
        }
        if span.end > line.text.len() {
            diagnostics.push(SpanDiagnostic::OutOfBounds { line: line.number, start: span.start, end: span.end });
        }
        for offset in [span.start, span.end] {
            if offset <= line.text.len() && !line.text.is_char_boundary(offset) {
                diagnostics.push(SpanDiagnostic::NotCharBoundary { line: line.number, offset });
            }
        }
        if span.start < previous_end {
            diagnostics.push(SpanDiagnostic::OutOfOrder {
                line: line.number,
                previous_end,
                start: span.start,
            });
        }
        previous_end = previous_end.max(span.end);
    }
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }

    let mut segments = Vec::new();
    let mut cursor = 0;
    for span in &line.spans {
        if span.start > cursor {
            segments.push(CodeSegment { text: line.text[cursor..span.start].to_string(), class: None });
        }
        segments.push(CodeSegment {
            text: line.text[span.start..span.end].to_string(),
            class: Some(span.class.clone()),
        });
        cursor = span.end;
    }
    if cursor < line.text.len() {
        segments.push(CodeSegment { text: line.text[cursor..].to_string(), class: None });
    }
    Ok(segments)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeSelection {
    Lines { start: u32, end: u32 },
    Chars { start_line: u32, start_col: usize, end_line: u32, end_col: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectionError {
    EmptyDocument,
    UnknownLine(u32),
    Reversed,
    ColumnOutOfBounds { line: u32, column: usize },
}

/// Resolve a selection against the supplied document generation.
pub fn resolve_selection(document: &CodeDocument, selection: &CodeSelection) -> Result<CodeSelection, SelectionError> {
    if document.lines.is_empty() {
        return Err(SelectionError::EmptyDocument);
    }
    match selection {
        CodeSelection::Lines { start, end } => {
            let start_pos = document.line_position(*start).ok_or(SelectionError::UnknownLine(*start))?;
            let end_pos = document.line_position(*end).ok_or(SelectionError::UnknownLine(*end))?;
            if start_pos > end_pos {
                return Err(SelectionError::Reversed);
            }
            Ok(selection.clone())
        }
        CodeSelection::Chars { start_line, start_col, end_line, end_col } => {
            let start_pos = document.line_position(*start_line).ok_or(SelectionError::UnknownLine(*start_line))?;
            let end_pos = document.line_position(*end_line).ok_or(SelectionError::UnknownLine(*end_line))?;
            if start_pos > end_pos {
                return Err(SelectionError::Reversed);
            }
            for (line, column) in [(*start_line, *start_col), (*end_line, *end_col)] {
                let text = &document.line(line).expect("validated line").text;
                if column > text.chars().count() {
                    return Err(SelectionError::ColumnOutOfBounds { line, column });
                }
            }
            Ok(selection.clone())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeIntent {
    Select { generation: String, selection: CodeSelection },
    Copy { generation: String, selection: Option<CodeSelection> },
    Download { generation: String },
    ToggleWrap { generation: String, wrap: bool },
}

#[derive(Props, Clone, PartialEq)]
pub struct CodeViewerProps {
    pub document: CodeDocument,
    #[props(default)]
    pub selected: Option<CodeSelection>,
    /// When set, a line click emits an inclusive range from this anchor.
    #[props(default)]
    pub range_anchor: Option<u32>,
    #[props(default)]
    pub wrap: bool,
    #[props(default)]
    pub on_intent: Option<EventHandler<CodeIntent>>,
    #[props(default = "Code viewer".to_string())]
    pub label: String,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn CodeViewer(props: CodeViewerProps) -> Element {
    let class = join_classes(&[
        CODE_VIEWER_CLASS,
        if props.wrap { CODE_VIEWER_WRAP_CLASS } else { "" },
        &props.class,
    ]);
    let document = props.document.clone();
    let generation = document.generation.clone();
    let on_intent = props.on_intent;
    let language = document.language.clone().unwrap_or_default();

    rsx! {
        section {
            class: "{class}",
            role: "region",
            "aria-label": "{props.label}",
            "data-generation": "{document.generation}",
            "data-final-newline": if document.ends_with_newline { "true" } else { "false" },
            div { class: "met-code-viewer-header",
                span { class: "met-code-language", "{language}" }
                span { class: "met-code-state", {code_state_label(&document.state)} }
                button {
                    r#type: "button",
                    onclick: {
                        let generation = generation.clone();
                        move |_| emit(on_intent, CodeIntent::Copy { generation: generation.clone(), selection: props.selected.clone() })
                    },
                    "Copy"
                }
                button {
                    r#type: "button",
                    onclick: {
                        let generation = generation.clone();
                        move |_| emit(on_intent, CodeIntent::Download { generation: generation.clone() })
                    },
                    "Download"
                }
                button {
                    r#type: "button",
                    "aria-pressed": if props.wrap { "true" } else { "false" },
                    onclick: {
                        let generation = generation.clone();
                        move |_| emit(on_intent, CodeIntent::ToggleWrap { generation: generation.clone(), wrap: !props.wrap })
                    },
                    "Wrap"
                }
            }

            match &document.state {
                CodeContentState::Text => rsx! {
                    div { class: "met-code-lines", role: "list",
                        for line in document.lines.iter() {
                            {
                                let line_number = line.number;
                                let selected_line = props.selected.as_ref().is_some_and(|selection| selection_contains_line(selection, line_number));
                                let line_class = join_classes(&[
                                    CODE_LINE_CLASS,
                                    if selected_line { CODE_LINE_SELECTED_CLASS } else { "" },
                                ]);
                                let segments = line_segments(line);
                                let generation = document.generation.clone();
                                let on_intent = props.on_intent;
                                let range_anchor = props.range_anchor;
                                rsx! {
                                    div { key: "{line_number}", class: "{line_class}", role: "listitem",
                                        button {
                                            r#type: "button",
                                            class: "{CODE_LINE_NUMBER_CLASS}",
                                            "aria-label": "Select line {line_number}",
                                            "aria-pressed": if selected_line { "true" } else { "false" },
                                            onclick: move |_| {
                                                let selection = anchored_selection(range_anchor, line_number);
                                                emit(
                                                    on_intent,
                                                    CodeIntent::Select { generation: generation.clone(), selection },
                                                );
                                            },
                                            "{line_number}"
                                        }
                                        span { class: "{CODE_LINE_TEXT_CLASS}",
                                            match segments {
                                                Ok(segments) => rsx! {
                                                    for (index, segment) in segments.iter().enumerate() {
                                                        if let Some(class) = &segment.class {
                                                            span {
                                                                key: "{index}",
                                                                class: "{CODE_SPAN_CLASS} {class}",
                                                                "{segment.text}"
                                                            }
                                                        } else {
                                                            span { key: "{index}", "{segment.text}" }
                                                        }
                                                    }
                                                },
                                                Err(diagnostics) => rsx! {
                                                    "{line.text}"
                                                    span {
                                                        class: "{CODE_DIAGNOSTIC_CLASS}",
                                                        role: "alert",
                                                        "Invalid highlighting: {diagnostics.iter().map(SpanDiagnostic::message).collect::<Vec<_>>().join(\"; \")}"
                                                    }
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                CodeContentState::Empty => rsx! {
                    p { class: "{CODE_NOTICE_CLASS}", role: "status", "Empty document" }
                },
                CodeContentState::Binary => rsx! {
                    p { class: "{CODE_NOTICE_CLASS}", role: "status", "Binary content is not displayed" }
                },
                CodeContentState::Unavailable(reason) => rsx! {
                    p { class: "{CODE_DIAGNOSTIC_CLASS}", role: "alert", "Unavailable: {reason}" }
                },
            }

            if document.truncated_lines > 0 {
                p { class: "{CODE_NOTICE_CLASS}", role: "status",
                    "Showing bounded content; {document.truncated_lines} more line(s) omitted"
                }
            }
            if document.ends_with_newline {
                span { class: "met-code-final-newline", "aria-hidden": "true", "⏎" }
            }
        }
    }
}

fn code_state_label(state: &CodeContentState) -> &'static str {
    match state {
        CodeContentState::Text => "text",
        CodeContentState::Empty => "empty",
        CodeContentState::Binary => "binary",
        CodeContentState::Unavailable(_) => "unavailable",
    }
}

fn anchored_selection(anchor: Option<u32>, line: u32) -> CodeSelection {
    match anchor {
        Some(anchor) => CodeSelection::Lines {
            start: anchor.min(line),
            end: anchor.max(line),
        },
        None => CodeSelection::Lines { start: line, end: line },
    }
}

fn selection_contains_line(selection: &CodeSelection, line: u32) -> bool {
    match selection {
        CodeSelection::Lines { start, end } => (*start..=*end).contains(&line),
        CodeSelection::Chars { start_line, end_line, .. } => (*start_line..=*end_line).contains(&line),
    }
}

fn emit(handler: Option<EventHandler<CodeIntent>>, intent: CodeIntent) {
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

    const GENERATION: &str = "doc-1";

    fn document() -> CodeDocument {
        CodeDocument::new(
            GENERATION,
            vec![
                CodeLine::new(1, "let x = 1;"),
                CodeLine::new(2, "let y = \"héllo\";"),
            ],
        )
    }

    fn segments_text(segments: &[CodeSegment]) -> String {
        segments.iter().map(|segment| segment.text.as_str()).collect()
    }

    #[test]
    fn validated_segments_rejoin_the_supplied_text() {
        let line = CodeLine::new(1, "let x = 1;").with_spans(vec![
            SyntaxSpan::new(0, 3, "kw"),
            SyntaxSpan::new(4, 5, "var"),
        ]);
        let segments = line_segments(&line).expect("valid spans");

        assert_eq!(segments_text(&segments), line.text);
        assert_eq!(segments[0].class.as_deref(), Some("kw"));
        assert_eq!(segments[1].text, " ");
    }

    #[test]
    fn tabs_empty_lines_and_astral_text_are_preserved() {
        let lines = [
            CodeLine::new(1, "\tindent"),
            CodeLine::new(2, ""),
            CodeLine::new(3, "emoji 🦀 and combining e\u{301}"),
        ];
        for line in lines {
            let segments = line_segments(&line).expect("no spans is valid");
            assert_eq!(segments_text(&segments), line.text);
        }
    }

    #[test]
    fn span_splitting_a_character_is_rejected() {
        let line = CodeLine::new(2, "héllo").with_spans(vec![SyntaxSpan::new(1, 2, "bad")]);
        let diagnostics = line_segments(&line).expect_err("must reject");

        assert!(diagnostics.iter().any(|diagnostic| matches!(diagnostic, SpanDiagnostic::NotCharBoundary { .. })));
    }

    #[test]
    fn overlapping_and_out_of_range_spans_are_rejected() {
        let line = CodeLine::new(1, "abcdef").with_spans(vec![
            SyntaxSpan::new(0, 4, "a"),
            SyntaxSpan::new(3, 6, "b"),
        ]);
        let diagnostics = line_segments(&line).expect_err("must reject");
        assert!(diagnostics.iter().any(|diagnostic| matches!(diagnostic, SpanDiagnostic::OutOfOrder { .. })));

        let line = CodeLine::new(1, "abc").with_spans(vec![SyntaxSpan::new(0, 9, "a")]);
        assert!(line_segments(&line).is_err());
    }

    #[test]
    fn line_ranges_resolve_only_to_supplied_coordinates() {
        let document = document();

        assert_eq!(
            resolve_selection(&document, &CodeSelection::Lines { start: 1, end: 2 }),
            Ok(CodeSelection::Lines { start: 1, end: 2 })
        );
        assert_eq!(
            resolve_selection(&document, &CodeSelection::Lines { start: 2, end: 1 }),
            Err(SelectionError::Reversed)
        );
        assert_eq!(
            resolve_selection(&document, &CodeSelection::Lines { start: 1, end: 9 }),
            Err(SelectionError::UnknownLine(9))
        );
    }

    #[test]
    fn character_columns_are_character_offsets_with_bounds() {
        let document = document();
        let selection = CodeSelection::Chars {
            start_line: 2,
            start_col: 0,
            end_line: 2,
            end_col: 16,
        };

        assert_eq!(resolve_selection(&document, &selection), Ok(selection.clone()));
        assert!(matches!(
            resolve_selection(
                &document,
                &CodeSelection::Chars { start_line: 2, start_col: 0, end_line: 2, end_col: 99 },
            ),
            Err(SelectionError::ColumnOutOfBounds { .. })
        ));
    }

    #[test]
    fn anchored_clicks_are_inclusive_and_ordered() {
        assert_eq!(
            anchored_selection(Some(5), 2),
            CodeSelection::Lines { start: 2, end: 5 }
        );
        assert_eq!(anchored_selection(None, 2), CodeSelection::Lines { start: 2, end: 2 });
    }

    #[test]
    fn selection_marks_every_covered_line() {
        assert!(selection_contains_line(&CodeSelection::Lines { start: 2, end: 5 }, 3));
        assert!(!selection_contains_line(&CodeSelection::Lines { start: 2, end: 5 }, 6));
    }
}
