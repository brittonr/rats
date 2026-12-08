//! Closed mounted-browser fixture for the production read-only code viewer.
//!
//! The fixture owns the opaque document generation, the accepted selection and
//! the wrap preference. Every production intent is recorded; only a selection
//! that matches the current generation and an existing line coordinate becomes
//! a caller prop. A retired intent is retained so the mounted scenario can prove
//! that a replaced generation rejects it instead of selecting another line.

use dioxus::prelude::*;

use crate::CodeContentState;
use crate::CodeDocument;
use crate::CodeIntent;
use crate::CodeLine;
use crate::CodeSelection;
use crate::CodeViewer;
use crate::SyntaxSpan;
use crate::resolve_selection;

const FIXTURE_ID: &str = "mounted-code-view.meteorite.v1";
const GENERATION_ONE: &str = "code-doc-1";
const GENERATION_TWO: &str = "code-doc-2";
const RANGE_ANCHOR: u32 = 3;

/// Mounts supplied code documents over the production component.
#[component]
pub fn BrowserMountedCodeViewFixture() -> Element {
    let mut generation_index = use_signal(|| 0_usize);
    let mut selected = use_signal(|| Some(CodeSelection::Lines { start: 2, end: 3 }));
    let mut primary_wrap = use_signal(|| false);
    let mut secondary_wrap = use_signal(|| false);
    let mut primary_intents = use_signal(|| 0_usize);
    let mut secondary_intents = use_signal(|| 0_usize);
    let mut select_intents = use_signal(|| 0_usize);
    let mut copy_intents = use_signal(|| 0_usize);
    let mut download_intents = use_signal(|| 0_usize);
    let mut wrap_intents = use_signal(|| 0_usize);
    let mut accepted_count = use_signal(|| 0_usize);
    let mut rejected_count = use_signal(|| 0_usize);
    let mut last_intent = use_signal(|| String::from("none"));
    let mut last_intent_generation = use_signal(|| String::from("none"));
    let mut retired_intent = use_signal(|| None::<(String, CodeSelection)>);

    let generation = code_generation(generation_index());
    let primary_document = code_document(generation, true);
    let mut secondary_document = code_document("code-doc-secondary", false);
    secondary_document.lines.push(CodeLine::new(8, format!("long {}", "x".repeat(180))));
    let empty_document = CodeDocument::new("code-doc-empty", Vec::new()).with_state(CodeContentState::Empty);
    let binary_document = CodeDocument::new("code-doc-binary", Vec::new()).with_state(CodeContentState::Binary);
    let mut truncated_document = code_document("code-doc-truncated", false);
    truncated_document.truncated_lines = 2;
    let selected_value = selected();

    rsx! {
        section {
            id: "mounted-code-view-runtime-fixture",
            "data-mounted-code-view-fixture": FIXTURE_ID,
            "data-mounted-code-view-ready": "true",
            "data-mounted-code-view-generation": generation,
            "data-mounted-code-view-selected": selection_label(selected_value.as_ref()),
            "data-mounted-code-view-primary-wrap": if primary_wrap() { "true" } else { "false" },
            "data-mounted-code-view-secondary-wrap": if secondary_wrap() { "true" } else { "false" },
            "data-mounted-code-view-intent-count": primary_intents(),
            "data-mounted-code-view-secondary-intent-count": secondary_intents(),
            "data-mounted-code-view-select-count": select_intents(),
            "data-mounted-code-view-copy-count": copy_intents(),
            "data-mounted-code-view-download-count": download_intents(),
            "data-mounted-code-view-wrap-count": wrap_intents(),
            "data-mounted-code-view-accepted-count": accepted_count(),
            "data-mounted-code-view-rejected-count": rejected_count(),
            "data-mounted-code-view-last-intent": last_intent(),
            "data-mounted-code-view-last-intent-generation": last_intent_generation(),
            "data-mounted-code-view-retired-intent-generation": retired_intent()
                .map(|(generation, _)| generation)
                .unwrap_or_default(),

            div {
                id: "code-view-scroll",
                style: "max-height: 3.5rem; overflow: auto;",
                div { id: "mounted-code-view-primary",
                    CodeViewer {
                        document: primary_document,
                        selected: selected_value.clone(),
                        range_anchor: RANGE_ANCHOR,
                        wrap: primary_wrap(),
                        label: "Mounted code view primary",
                        on_intent: move |intent| {
                            primary_intents += 1;
                            match intent {
                                CodeIntent::Select { generation, selection } => {
                                    select_intents += 1;
                                    last_intent.set(format!("select:{}", selection_label(Some(&selection))));
                                    last_intent_generation.set(generation.clone());
                                    let current = code_generation(generation_index());
                                    let document = code_document(&current, true);
                                    if generation == current
                                        && resolve_selection(&document, &selection).is_ok()
                                    {
                                        selected.set(Some(selection.clone()));
                                        accepted_count += 1;
                                        retired_intent.set(Some((generation, selection)));
                                    } else {
                                        rejected_count += 1;
                                    }
                                }
                                CodeIntent::Copy { generation, .. } => {
                                    copy_intents += 1;
                                    last_intent.set(String::from("copy"));
                                    last_intent_generation.set(generation);
                                }
                                CodeIntent::Download { generation } => {
                                    download_intents += 1;
                                    last_intent.set(String::from("download"));
                                    last_intent_generation.set(generation);
                                }
                                CodeIntent::ToggleWrap { generation, wrap } => {
                                    wrap_intents += 1;
                                    last_intent.set(format!("wrap:{wrap}"));
                                    last_intent_generation.set(generation);
                                    primary_wrap.set(wrap);
                                }
                            }
                        },
                    }
                }
            }

            div { id: "mounted-code-view-secondary",
                CodeViewer {
                    document: secondary_document,
                    selected: None::<CodeSelection>,
                    wrap: secondary_wrap(),
                    label: "Mounted code view secondary",
                    on_intent: move |intent| {
                        secondary_intents += 1;
                        if let CodeIntent::ToggleWrap { wrap, .. } = intent {
                            secondary_wrap.set(wrap);
                        }
                    },
                }
            }

            div { id: "mounted-code-view-empty",
                CodeViewer {
                    document: empty_document,
                    label: "Mounted empty code view",
                }
            }
            div { id: "mounted-code-view-binary",
                CodeViewer {
                    document: binary_document,
                    label: "Mounted binary code view",
                }
            }
            div { id: "mounted-code-view-truncated",
                CodeViewer {
                    document: truncated_document,
                    label: "Mounted truncated code view",
                }
            }

            button {
                id: "code-view-replace-generation",
                r#type: "button",
                onclick: move |_| generation_index.set(1),
                "Replace document generation"
            }
            button {
                id: "code-view-apply-retired",
                r#type: "button",
                onclick: move |_| {
                    let Some((intent_generation, selection)) = retired_intent() else {
                        return;
                    };
                    if intent_generation != code_generation(generation_index()) {
                        rejected_count += 1;
                        last_intent.set(format!("rejected:{}", selection_label(Some(&selection))));
                        last_intent_generation.set(intent_generation);
                    }
                },
                "Apply retired selection intent"
            }
            button {
                id: "code-view-clear-selection",
                r#type: "button",
                onclick: move |_| selected.set(None),
                "Clear accepted selection"
            }
        }
    }
}

fn code_generation(index: usize) -> &'static str {
    if index == 0 { GENERATION_ONE } else { GENERATION_TWO }
}

fn code_document(generation: &str, final_newline: bool) -> CodeDocument {
    let revision = if generation == GENERATION_TWO { 2 } else { 1 };
    CodeDocument::new(
        generation,
        vec![
            CodeLine::new(1, "\tlet alpha = 1;")
                .with_spans(vec![SyntaxSpan::new(1, 4, "keyword"), SyntaxSpan::new(5, 10, "variable")]),
            CodeLine::new(2, ""),
            CodeLine::new(3, "combining e\u{301} and astral \u{1f980}"),
            CodeLine::new(4, "fn main() {"),
            CodeLine::new(5, "    return 0;"),
            CodeLine::new(6, "overlap").with_spans(vec![
                SyntaxSpan::new(0, 5, "first"),
                SyntaxSpan::new(4, 7, "second"),
                SyntaxSpan::new(0, 99, "out-of-range"),
                SyntaxSpan::new(5, 2, "reversed"),
            ]),
            CodeLine::new(7, format!("tail revision {revision}")),
        ],
    )
    .with_language("rust")
    .with_final_newline(final_newline)
}

fn selection_label(selection: Option<&CodeSelection>) -> String {
    match selection {
        None => String::from("none"),
        Some(CodeSelection::Lines { start, end }) => format!("lines:{start}-{end}"),
        Some(CodeSelection::Chars {
            start_line,
            start_col,
            end_line,
            end_col,
        }) => {
            format!("chars:{start_line}:{start_col}-{end_line}:{end_col}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_documents_keep_stable_line_numbers_across_generations() {
        let first = code_document(GENERATION_ONE, true);
        let second = code_document(GENERATION_TWO, true);
        assert_eq!(first.lines.len(), second.lines.len());
        assert_eq!(
            first.lines.iter().map(|line| line.number).collect::<Vec<_>>(),
            second.lines.iter().map(|line| line.number).collect::<Vec<_>>()
        );
        assert_ne!(first.generation, second.generation);
        assert_ne!(first.lines[6].text, second.lines[6].text);
    }

    #[test]
    fn fixture_document_carries_tabs_empty_combining_and_astral_text() {
        let document = code_document(GENERATION_ONE, true);
        assert!(document.ends_with_newline);
        assert!(document.lines[0].text.starts_with('\t'));
        assert_eq!(document.lines[1].text, "");
        assert!(document.lines[2].text.contains("e\u{301}"));
        assert!(document.lines[2].text.contains('\u{1f980}'));
    }

    #[test]
    fn fixture_malformed_spans_are_rejected_and_preserve_plain_text() {
        let document = code_document(GENERATION_ONE, true);
        assert!(crate::line_segments(&document.lines[5]).is_err());
        assert_eq!(document.lines[5].text, "overlap");
    }

    #[test]
    fn retired_generation_cannot_resolve_in_the_replacement_document() {
        let replacement = code_document(GENERATION_TWO, true);
        let stale = CodeSelection::Lines { start: 3, end: 7 };
        assert_eq!(resolve_selection(&replacement, &stale), Ok(stale.clone()));
        let missing = CodeSelection::Lines { start: 30, end: 70 };
        assert_eq!(resolve_selection(&replacement, &missing), Err(crate::SelectionError::UnknownLine(30)));
    }
}
