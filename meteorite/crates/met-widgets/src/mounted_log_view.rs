//! Closed mounted-browser fixture for the production bounded log view.
//!
//! The fixture is the caller: it owns the stream generation, retention bound,
//! follow preference, search state, marks and lifecycle. Chunks arrive through
//! explicit fixture controls, including an astral scalar in its own chunk and a
//! combining sequence split across two chunks. A retired generation is kept so
//! a late append can be rejected instead of mutating the replacement stream.

use dioxus::prelude::*;

use crate::LogIntent;
use crate::LogLineMark;
use crate::LogMarkKind;
use crate::LogSearch;
use crate::LogSourceGap;
use crate::LogStream;
use crate::LogStreamState;
use crate::LogView;
use crate::find_matches;

const FIXTURE_ID: &str = "mounted-log-view.meteorite.v1";
const GENERATION_ONE: &str = "log-gen-1";
const GENERATION_TWO: &str = "log-gen-2";
const RETENTION_CHARS: usize = 512;

/// Mounts caller-owned log streams over the production component.
#[component]
pub fn BrowserMountedLogViewFixture() -> Element {
    let mut stream = use_signal(|| log_stream(GENERATION_ONE));
    let mut retired_stream = use_signal(|| None::<LogStream>);
    let mut follow = use_signal(|| true);
    let mut search = use_signal(LogSearch::default);
    let mut marks = use_signal(|| vec![error_mark(0)]);
    let mut last_intent = use_signal(|| String::from("none"));
    let mut follow_intents = use_signal(|| 0_usize);
    let mut search_intents = use_signal(|| 0_usize);
    let mut select_intents = use_signal(|| 0_usize);
    let mut read_more_intents = use_signal(|| 0_usize);
    let mut rejected_late = use_signal(|| 0_usize);

    let current = stream();
    let line_count = current.lines().len();
    let search_state = search();
    let generation = current.generation.clone();
    let state_label = current.state().label();
    let dropped_chars = current.dropped_chars();
    let gap_count = current.source_gaps().len();

    rsx! {
        section {
            id: "mounted-log-view-runtime-fixture",
            "data-mounted-log-view-fixture": FIXTURE_ID,
            "data-mounted-log-view-ready": "true",
            "data-mounted-log-view-generation": "{generation}",
            "data-mounted-log-view-state": "{state_label}",
            "data-mounted-log-view-follow": if follow() { "true" } else { "false" },
            "data-mounted-log-view-line-count": line_count,
            "data-mounted-log-view-dropped-chars": dropped_chars,
            "data-mounted-log-view-gap-count": gap_count,
            "data-mounted-log-view-search-query": "{search_state.query}",
            "data-mounted-log-view-search-match-count": search_state.matches.len(),
            "data-mounted-log-view-search-active": search_state.active.map_or_else(String::new, |index| index.to_string()),
            "data-mounted-log-view-follow-intent-count": follow_intents(),
            "data-mounted-log-view-search-intent-count": search_intents(),
            "data-mounted-log-view-select-intent-count": select_intents(),
            "data-mounted-log-view-read-more-intent-count": read_more_intents(),
            "data-mounted-log-view-rejected-late-count": rejected_late(),
            "data-mounted-log-view-last-intent": last_intent(),
            "data-mounted-log-view-authorized-effects": "0",
            "data-mounted-log-view-chunk-boundary": "astral-scalar-then-split-combining-sequence",

            div { id: "mounted-log-view-mount",
                LogView {
                    stream: current,
                    follow: follow(),
                    search: search_state.clone(),
                    marks: marks(),
                    label: "Mounted log view",
                    on_intent: move |intent| {
                        let intent_generation = log_intent_generation(&intent);
                        if intent_generation != stream().generation {
                            rejected_late += 1;
                            last_intent.set(format!("rejected:{intent_generation}"));
                            return;
                        }
                        match intent {
                            LogIntent::ToggleFollow { follow: next, .. } => {
                                follow_intents += 1;
                                last_intent.set(format!("follow:{next}"));
                                follow.set(next);
                            }
                            LogIntent::SearchChanged { query, .. } => {
                                search_intents += 1;
                                last_intent.set(format!("search:{query}"));
                                let stream = stream();
                                let lines = stream.lines();
                                let matches = find_matches(&lines, &query, false);
                                let active = (!matches.is_empty()).then_some(0);
                                search.set(LogSearch { query, matches, active });
                            }
                            LogIntent::SearchNext { .. } => {
                                search_intents += 1;
                                last_intent.set(String::from("search-next"));
                                advance_search(search, true);
                            }
                            LogIntent::SearchPrevious { .. } => {
                                search_intents += 1;
                                last_intent.set(String::from("search-previous"));
                                advance_search(search, false);
                            }
                            LogIntent::SelectLine { line, .. } => {
                                select_intents += 1;
                                last_intent.set(format!("select:{line}"));
                            }
                            LogIntent::ReadMore { .. } => {
                                read_more_intents += 1;
                                last_intent.set(String::from("read-more"));
                            }
                        }
                    },
                }
            }

            button {
                id: "log-append-chunks",
                r#type: "button",
                onclick: move |_| {
                    let mut value = stream.write();
                    value.append("boot ok\n");
                    value.append("alpha \u{03b1}\n");
                    value.append("\u{1f980}");
                    value.append("e");
                    value.append("\u{0301}");
                    value.append(" tail");
                },
                "Append controlled chunks"
            }
            button {
                id: "log-fill",
                r#type: "button",
                onclick: move |_| {
                    let mut value = stream.write();
                    for index in 0..30 {
                        value.append(&format!("line {index}\n"));
                    }
                },
                "Append scrollable lines"
            }
            button {
                id: "log-append-follow",
                r#type: "button",
                onclick: move |_| stream.write().append("follow line\n"),
                "Append one line"
            }
            button {
                id: "log-append-markup",
                r#type: "button",
                onclick: move |_| stream.write().append("<b>bold</b>\u{1b}[31mred\u{1b}[0m\n"),
                "Append markup-looking text"
            }
            button {
                id: "log-append-long",
                r#type: "button",
                onclick: move |_| {
                    stream.write().append(&format!("\nlong {}\n", "x".repeat(160)));
                },
                "Append long line"
            }
            button {
                id: "log-overflow",
                r#type: "button",
                onclick: move |_| {
                    stream.write().append(&"0123456789".repeat(60));
                },
                "Overflow retention bound"
            }
            button {
                id: "log-source-gap",
                r#type: "button",
                onclick: move |_| {
                    stream.write().set_source_gaps(vec![LogSourceGap {
                        after_line: 0,
                        omitted_chars: 12,
                        reason: String::from("transport bound"),
                    }]);
                },
                "Declare source gap"
            }
            button {
                id: "log-complete",
                r#type: "button",
                onclick: move |_| stream.write().set_state(LogStreamState::Complete),
                "Mark stream complete"
            }
            button {
                id: "log-replace-stream",
                r#type: "button",
                onclick: move |_| {
                    retired_stream.set(Some(stream()));
                    let mut replacement = log_stream(GENERATION_TWO);
                    replacement.append("replacement generation\n");
                    stream.set(replacement);
                    follow.set(true);
                    search.set(LogSearch::default());
                    marks.set(Vec::new());
                },
                "Replace stream generation"
            }
            button {
                id: "log-deliver-late",
                r#type: "button",
                onclick: move |_| {
                    let Some(mut retired) = retired_stream() else {
                        return;
                    };
                    retired.append(" late");
                    if retired.generation != stream().generation {
                        rejected_late += 1;
                        last_intent.set(format!("late-rejected:{}", retired.generation));
                    }
                },
                "Deliver late chunk to retired stream"
            }
        }
    }
}

fn log_stream(generation: &str) -> LogStream {
    LogStream::new(generation, RETENTION_CHARS)
}

fn error_mark(line: usize) -> LogLineMark {
    LogLineMark {
        line,
        kind: LogMarkKind::Error,
        label: Some(String::from("error")),
    }
}

fn advance_search(mut search: Signal<LogSearch>, forward: bool) {
    let mut state = search.write();
    if state.matches.is_empty() {
        return;
    }
    let count = state.matches.len();
    state.active = Some(match (state.active, forward) {
        (None, true) => 0,
        (None, false) => count - 1,
        (Some(index), true) => (index + 1) % count,
        (Some(index), false) => (index + count - 1) % count,
    });
}

fn log_intent_generation(intent: &LogIntent) -> String {
    match intent {
        LogIntent::ToggleFollow { generation, .. }
        | LogIntent::SearchChanged { generation, .. }
        | LogIntent::SearchNext { generation }
        | LogIntent::SearchPrevious { generation }
        | LogIntent::SelectLine { generation, .. }
        | LogIntent::ReadMore { generation } => generation.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_chunks_preserve_unicode_and_invent_no_newline() {
        let mut stream = log_stream(GENERATION_ONE);
        stream.append("boot ok\n");
        stream.append("alpha \u{03b1}\n");
        stream.append("\u{1f980}");
        stream.append("e");
        stream.append("\u{0301}");
        stream.append(" tail");

        assert_eq!(stream.text(), "boot ok\nalpha \u{03b1}\n\u{1f980}e\u{0301} tail");
        assert_eq!(stream.lines(), vec!["boot ok", "alpha \u{03b1}", "\u{1f980}e\u{0301} tail"]);
    }

    #[test]
    fn fixture_retention_overflow_is_visible_and_counted() {
        let mut stream = log_stream(GENERATION_ONE);
        stream.append(&"0123456789".repeat(60));
        assert_eq!(stream.text().chars().count(), RETENTION_CHARS);
        assert!(stream.dropped_chars() > 0);
    }

    #[test]
    fn fixture_search_uses_the_supplied_lines() {
        let mut stream = log_stream(GENERATION_ONE);
        stream.append("error: one\nok\nerror: two\n");
        let lines = stream.lines();
        let matches = find_matches(&lines, "error", false);
        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].line, 0);
        assert_eq!(matches[1].line, 2);
    }

    #[test]
    fn fixture_marks_html_and_ansi_as_inert_text() {
        let mut stream = log_stream(GENERATION_ONE);
        stream.append("<b>bold</b>\u{1b}[31mred\u{1b}[0m\n");
        assert_eq!(stream.text(), "<b>bold</b>\u{1b}[31mred\u{1b}[0m\n");
        assert_eq!(stream.lines(), vec!["<b>bold</b>\u{1b}[31mred\u{1b}[0m"]);
    }

    #[test]
    fn replacement_stream_has_a_distinct_generation() {
        let first = log_stream(GENERATION_ONE);
        let second = log_stream(GENERATION_TWO);
        assert_ne!(first.generation, second.generation);
    }
}
