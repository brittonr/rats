//! Bounded read-only log presentation over caller-supplied chunks.
//!
//! Retention is an explicit tail-character policy. Source gaps, retention drops
//! and filtered/search omissions stay distinct. The renderer is inert: text is
//! escaped, ANSI/HTML is never interpreted, and no network or filesystem work
//! happens. Follow, search, selection and read-more are typed intents.

use dioxus::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_LOG_INSTANCE: AtomicUsize = AtomicUsize::new(0);

const LOG_VIEW_CLASS: &str = "met-log-view";
const LOG_LINE_CLASS: &str = "met-log-line";
const LOG_LINE_ACTIVE_CLASS: &str = "met-log-line--active";
const LOG_LINE_ERROR_CLASS: &str = "met-log-line--error";
const LOG_LINE_MATCH_CLASS: &str = "met-log-line--match";
const LOG_NOTICE_CLASS: &str = "met-log-notice";

/// Retention is counted in Unicode scalar values, not bytes or display cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogRetention {
    pub max_chars: usize,
}

impl LogRetention {
    pub fn tail_chars(max_chars: usize) -> Self {
        Self { max_chars }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogStreamState {
    #[default]
    Connected,
    Complete,
    Empty,
    Missing,
    Stale,
    Disconnected,
}

impl LogStreamState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Connected => "connected",
            Self::Complete => "complete",
            Self::Empty => "empty",
            Self::Missing => "missing",
            Self::Stale => "stale",
            Self::Disconnected => "disconnected",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogSourceGap {
    /// Zero-based display line after which the source omitted content.
    pub after_line: usize,
    pub omitted_chars: usize,
    pub reason: String,
}

/// Caller-owned bounded text buffer.
///
/// Appending chunks is exact: no newline is invented or dropped, and trimming
/// only happens when the declared character bound is exceeded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogStream {
    pub generation: String,
    pub retention: LogRetention,
    text: String,
    dropped_chars: usize,
    dropped_newlines: usize,
    source_gaps: Vec<LogSourceGap>,
    state: LogStreamState,
}

impl LogStream {
    pub fn new(generation: impl Into<String>, max_chars: usize) -> Self {
        Self {
            generation: generation.into(),
            retention: LogRetention::tail_chars(max_chars),
            text: String::new(),
            dropped_chars: 0,
            dropped_newlines: 0,
            source_gaps: Vec::new(),
            state: LogStreamState::Empty,
        }
    }

    pub fn append(&mut self, chunk: &str) {
        if chunk.is_empty() {
            return;
        }
        self.text.push_str(chunk);
        if self.state == LogStreamState::Empty {
            self.state = LogStreamState::Connected;
        }
        self.trim_to_retention();
    }

    pub fn set_state(&mut self, state: LogStreamState) {
        self.state = state;
    }

    pub fn set_source_gaps(&mut self, gaps: Vec<LogSourceGap>) {
        self.source_gaps = gaps;
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn dropped_chars(&self) -> usize {
        self.dropped_chars
    }

    pub fn dropped_newlines(&self) -> usize {
        self.dropped_newlines
    }

    pub fn source_gaps(&self) -> &[LogSourceGap] {
        &self.source_gaps
    }

    pub fn state(&self) -> LogStreamState {
        self.state
    }

    pub fn lines(&self) -> Vec<&str> {
        if self.text.is_empty() {
            return Vec::new();
        }
        let mut lines = self.text.split('\n').collect::<Vec<_>>();
        if self.text.ends_with('\n') {
            lines.pop();
        }
        lines
    }

    fn trim_to_retention(&mut self) {
        let mut count = self.text.chars().count();
        if count <= self.retention.max_chars {
            return;
        }
        let mut removed = 0;
        let mut removed_newlines = 0;
        let mut byte_end = 0;
        for (byte_index, character) in self.text.char_indices() {
            if count <= self.retention.max_chars {
                break;
            }
            removed += 1;
            if character == '\n' {
                removed_newlines += 1;
            }
            count -= 1;
            byte_end = byte_index + character.len_utf8();
        }
        if byte_end > 0 {
            self.text.drain(..byte_end);
            self.dropped_chars = self.dropped_chars.saturating_add(removed);
            self.dropped_newlines = self.dropped_newlines.saturating_add(removed_newlines);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogMatch {
    /// Zero-based display line.
    pub line: usize,
    /// Byte offset within the line.
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LogSearch {
    pub query: String,
    pub matches: Vec<LogMatch>,
    /// Index into `matches`, not a line number.
    pub active: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogMarkKind {
    Error,
    Warning,
    Match,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLineMark {
    pub line: usize,
    pub kind: LogMarkKind,
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogIntent {
    ToggleFollow { generation: String, follow: bool },
    SearchChanged { generation: String, query: String },
    SearchNext { generation: String },
    SearchPrevious { generation: String },
    SelectLine { generation: String, line: usize },
    ReadMore { generation: String },
}

/// Resolve a scroll observation into the single follow transition the caller
/// should accept. At-tail while not following resumes; leaving the tail while
/// following stops following. No other transition is requested.
pub fn log_follow_on_scroll(at_tail: bool, follow: bool) -> Option<bool> {
    match (at_tail, follow) {
        (false, true) => Some(false),
        (true, false) => Some(true),
        _ => None,
    }
}

/// Upward wheel input means the reader is inspecting earlier text; downward
/// wheel input never silently re-enables follow (the reader uses Follow/End).
pub fn log_follow_on_wheel(delta_y: f64, follow: bool) -> Option<bool> {
    (delta_y < 0.0 && follow).then_some(false)
}

pub fn log_follow_on_key(key: &Key, follow: bool) -> Option<bool> {
    match key {
        Key::ArrowUp | Key::PageUp | Key::Home if follow => Some(false),
        Key::End if !follow => Some(true),
        _ => None,
    }
}

/// Follow intent already reported for one caller snapshot.
///
/// A caller that rejects a stale generation must see a fresh gesture after the
/// next snapshot instead of a suppressed request sticking forever, so the
/// recorded generation is part of the request identity rather than a signal
/// reset on a prop change.
#[derive(Debug, Clone, PartialEq, Eq)]
struct FollowRequest {
    generation: String,
    follow: bool,
}

fn follow_request_is_outstanding(request: Option<FollowRequest>, generation: &str, follow: bool) -> bool {
    request.is_some_and(|request| request.generation == generation && request.follow == follow)
}

/// Whether the supplied scroll metrics sit within the tail tolerance.
pub fn log_is_at_tail(scroll_top: f64, client_height: f64, scroll_height: f64, tolerance: f64) -> bool {
    if !(scroll_top.is_finite() && client_height.is_finite() && scroll_height.is_finite()) {
        return false;
    }
    let remaining = (scroll_height - client_height - scroll_top).max(0.0);
    remaining <= tolerance.max(0.0)
}

fn log_instance_id(raw: usize) -> String {
    format!("met-log-instance-{raw}")
}

#[cfg(any(target_arch = "wasm32", test))]
fn log_scroll_to_bottom_eval(instance: &str) -> String {
    format!(
        "(()=>{{const root=document.querySelector('[data-log-instance=\"{instance}\"]');if(!root)return;root.scrollTop=root.scrollHeight;}})()"
    )
}

/// Pure search helper shared by callers and fixtures. Results are bounded by
/// the caller's supplied lines; an empty query returns no matches.
pub fn find_matches(lines: &[&str], query: &str, case_sensitive: bool) -> Vec<LogMatch> {
    if query.is_empty() {
        return Vec::new();
    }
    let needle = if case_sensitive { query.to_string() } else { query.to_lowercase() };
    let mut matches = Vec::new();
    for (line_index, line) in lines.iter().enumerate() {
        let haystack = if case_sensitive { (*line).to_string() } else { line.to_lowercase() };
        let mut offset = 0;
        while let Some(found) = haystack[offset..].find(&needle) {
            let start = offset + found;
            let end = start + needle.len();
            // Lowercasing can change byte length; only report matches that map
            // exactly onto the supplied text.
            if line.is_char_boundary(start) && line.is_char_boundary(end) {
                matches.push(LogMatch { line: line_index, start, end });
            }
            offset = end.max(start + 1);
            if offset >= haystack.len() {
                break;
            }
        }
    }
    matches
}

#[derive(Props, Clone, PartialEq)]
pub struct LogViewProps {
    pub stream: LogStream,
    #[props(default)]
    pub follow: bool,
    #[props(default)]
    pub search: LogSearch,
    #[props(default)]
    pub marks: Vec<LogLineMark>,
    #[props(default)]
    pub on_intent: Option<EventHandler<LogIntent>>,
    #[props(default = "Log".to_string())]
    pub label: String,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn LogView(props: LogViewProps) -> Element {
    let instance = use_hook(|| log_instance_id(NEXT_LOG_INSTANCE.fetch_add(1, Ordering::Relaxed)));
    let class = join_classes(&[LOG_VIEW_CLASS, &props.class]);
    let stream = props.stream.clone();
    let generation = stream.generation.clone();
    let on_intent = props.on_intent;
    let lines = stream.lines();
    let lines = lines.iter().map(|line| line.to_string()).collect::<Vec<_>>();
    let search = props.search.clone();
    let mut last_follow_request = use_signal(|| None::<FollowRequest>);
    let line_count = lines.len();

    #[cfg(target_arch = "wasm32")]
    {
        let instance = instance.clone();
        use_effect(use_reactive((&props.follow, &line_count), move |(follow, _line_count)| {
            if follow {
                let _ = dioxus::document::eval(&log_scroll_to_bottom_eval(&instance));
            }
        }));
    }

    rsx! {
        section {
            class: "{class}",
            role: "region",
            "aria-label": "{props.label}",
            "data-generation": "{stream.generation}",
            "data-state": "{stream.state.label()}",
            div { class: "met-log-view-header",
                span { class: "met-log-state", {stream.state.label()} }
                button {
                    r#type: "button",
                    "aria-pressed": if props.follow { "true" } else { "false" },
                    onclick: {
                        let generation = generation.clone();
                        move |_| emit(on_intent, LogIntent::ToggleFollow { generation: generation.clone(), follow: !props.follow })
                    },
                    if props.follow { "Following" } else { "Follow" }
                }
                input {
                    r#type: "search",
                    value: "{search.query}",
                    placeholder: "Search log",
                    "aria-label": "Search log",
                    oninput: {
                        let generation = generation.clone();
                        move |event: FormEvent| emit(
                            on_intent,
                            LogIntent::SearchChanged { generation: generation.clone(), query: event.value() },
                        )
                    },
                }
                button {
                    r#type: "button",
                    disabled: search.matches.is_empty(),
                    onclick: {
                        let generation = generation.clone();
                        move |_| emit(on_intent, LogIntent::SearchPrevious { generation: generation.clone() })
                    },
                    "Previous"
                }
                button {
                    r#type: "button",
                    disabled: search.matches.is_empty(),
                    onclick: {
                        let generation = generation.clone();
                        move |_| emit(on_intent, LogIntent::SearchNext { generation: generation.clone() })
                    },
                    "Next"
                }
                button {
                    r#type: "button",
                    onclick: {
                        let generation = generation.clone();
                        move |_| emit(on_intent, LogIntent::ReadMore { generation: generation.clone() })
                    },
                    "Read more"
                }
            }

            if stream.dropped_chars() > 0 {
                p { class: "{LOG_NOTICE_CLASS}", role: "status",
                    "Retention dropped {stream.dropped_chars()} character(s), including {stream.dropped_newlines()} newline(s); the first line may be partial"
                }
                span { class: "met-log-retention-marker", "aria-hidden": "true", "…" }
            }
            for gap in stream.source_gaps().iter() {
                p { key: "gap-{gap.after_line}", class: "{LOG_NOTICE_CLASS}", role: "status",
                    "Source gap after visible line {gap.after_line}: {gap.omitted_chars} character(s) omitted ({gap.reason})"
                }
            }

            if lines.is_empty() {
                p { class: "met-log-empty", role: "status", "No log text" }
            }
            div {
                class: "met-log-lines",
                role: "log",
                tabindex: "0",
                "aria-label": "{props.label} text",
                "aria-live": "polite",
                "aria-relevant": "additions",
                "data-log-instance": "{instance}",
                "data-follow": if props.follow { "true" } else { "false" },
                "data-line-count": "{line_count}",
                style: "max-height: 24rem; overflow: auto;",
                onwheel: {
                    let generation = generation.clone();
                    move |event: WheelEvent| {
                        if let Some(next) = log_follow_on_wheel(event.delta().strip_units().y, props.follow)
                            && !follow_request_is_outstanding(last_follow_request(), &generation, next)
                        {
                            last_follow_request.set(Some(FollowRequest {
                                generation: generation.clone(),
                                follow: next,
                            }));
                            emit(
                                on_intent,
                                LogIntent::ToggleFollow { generation: generation.clone(), follow: next },
                            );
                        }
                    }
                },
                onkeydown: {
                    let generation = generation.clone();
                    move |event: KeyboardEvent| {
                        if event.is_composing() {
                            return;
                        }
                        if let Some(next) = log_follow_on_key(&event.key(), props.follow)
                            && !follow_request_is_outstanding(last_follow_request(), &generation, next)
                        {
                            event.prevent_default();
                            last_follow_request.set(Some(FollowRequest {
                                generation: generation.clone(),
                                follow: next,
                            }));
                            emit(
                                on_intent,
                                LogIntent::ToggleFollow { generation: generation.clone(), follow: next },
                            );
                        }
                    }
                },
                for (line_index, line) in lines.iter().enumerate() {
                    {
                        let active_match = search
                            .active
                            .and_then(|index| search.matches.get(index))
                            .is_some_and(|log_match| log_match.line == line_index);
                        let line_marks = props.marks.iter().filter(|mark| mark.line == line_index).collect::<Vec<_>>();
                        let has_error = line_marks.iter().any(|mark| mark.kind == LogMarkKind::Error);
                        let has_match = line_marks.iter().any(|mark| mark.kind == LogMarkKind::Match) || active_match;
                        let mark_label = line_marks.iter().find_map(|mark| mark.label.clone()).unwrap_or_default();
                        let class = join_classes(&[
                            LOG_LINE_CLASS,
                            if active_match { LOG_LINE_ACTIVE_CLASS } else { "" },
                            if has_error { LOG_LINE_ERROR_CLASS } else { "" },
                            if has_match { LOG_LINE_MATCH_CLASS } else { "" },
                        ]);
                        let generation = generation.clone();
                        rsx! {
                            div { key: "{line_index}", class: "{class}", "data-line": "{line_index}",
                                span { class: "met-log-line-number", "aria-hidden": "true", "{line_index}" }
                                if !mark_label.is_empty() {
                                    span { class: "met-log-line-mark-label", "{mark_label}" }
                                }
                                button {
                                    r#type: "button",
                                    class: "met-log-line-text",
                                    onclick: move |_| emit(
                                        on_intent,
                                        LogIntent::SelectLine { generation: generation.clone(), line: line_index },
                                    ),
                                    "{line}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn emit(handler: Option<EventHandler<LogIntent>>, intent: LogIntent) {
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

    #[test]
    fn chunk_boundaries_never_invent_or_drop_newlines() {
        let mut stream = LogStream::new("gen", 10_000);
        stream.append("hello ");
        stream.append("world\n");
        stream.append("second");

        assert_eq!(stream.text(), "hello world\nsecond");
        assert_eq!(stream.lines(), vec!["hello world", "second"]);
        assert_eq!(stream.dropped_chars(), 0);
    }

    #[test]
    fn empty_appends_preserve_existing_text() {
        let mut stream = LogStream::new("gen", 100);
        stream.append("stable\n");
        stream.append("");

        assert_eq!(stream.text(), "stable\n");
        assert_eq!(stream.lines(), vec!["stable"]);
    }

    #[test]
    fn empty_read_does_not_become_completion() {
        let mut stream = LogStream::new("gen", 100);
        stream.append("");

        assert_eq!(stream.state(), LogStreamState::Empty);
        stream.set_state(LogStreamState::Complete);
        assert_eq!(stream.state(), LogStreamState::Complete);
        assert!(stream.text().is_empty());
    }

    #[test]
    fn retention_counts_characters_and_splits_only_at_boundaries() {
        let mut stream = LogStream::new("gen", 4);
        stream.append("hello🦀");

        assert_eq!(stream.text(), "llo🦀");
        assert_eq!(stream.dropped_chars(), 2);
        assert_eq!(stream.dropped_newlines(), 0);
        assert_eq!(stream.lines(), vec!["llo🦀"]);
    }

    #[test]
    fn retention_counts_dropped_newlines_distinctly() {
        let mut stream = LogStream::new("gen", 3);
        stream.append("a\nb\nc\nd");

        assert_eq!(stream.text(), "c\nd");
        assert_eq!(stream.dropped_chars(), 4);
        assert_eq!(stream.dropped_newlines(), 2);
    }

    #[test]
    fn source_gaps_remain_distinct_from_retention_drops() {
        let mut stream = LogStream::new("gen", 100);
        stream.append("a\n");
        stream.set_source_gaps(vec![LogSourceGap {
            after_line: 1,
            omitted_chars: 40,
            reason: "transport read bound".into(),
        }]);

        assert_eq!(stream.dropped_chars(), 0);
        assert_eq!(stream.source_gaps().len(), 1);
        assert_eq!(stream.source_gaps()[0].omitted_chars, 40);
    }

    #[test]
    fn search_matches_are_bounded_and_ordered() {
        let lines = ["error: one", "ok", "error: two"];
        let matches = find_matches(&lines, "error", false);

        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].line, 0);
        assert_eq!(matches[1].line, 2);
        assert_eq!(&lines[2][matches[1].start..matches[1].end], "error");
    }

    #[test]
    fn empty_query_has_no_matches() {
        assert!(find_matches(&["a"], "", false).is_empty());
    }

    #[test]
    fn text_resembling_markup_and_ansi_stays_plain_text() {
        let mut stream = LogStream::new("gen", 100);
        stream.append("<b>bold</b>\u{1b}[31mred\u{1b}[0m");

        assert_eq!(stream.text(), "<b>bold</b>\u{1b}[31mred\u{1b}[0m");
    }

    #[test]
    fn leaving_the_tail_requests_follow_off_and_returning_requests_follow_on() {
        assert_eq!(log_follow_on_scroll(false, true), Some(false));
        assert_eq!(log_follow_on_scroll(true, false), Some(true));
        assert_eq!(log_follow_on_scroll(true, true), None);
        assert_eq!(log_follow_on_scroll(false, false), None);
    }

    #[test]
    fn upward_wheel_stops_follow_but_downward_wheel_never_silently_resumes() {
        assert_eq!(log_follow_on_wheel(-1.0, true), Some(false));
        assert_eq!(log_follow_on_wheel(-0.1, true), Some(false));
        assert_eq!(log_follow_on_wheel(0.0, true), None);
        assert_eq!(log_follow_on_wheel(2.0, true), None);
        assert_eq!(log_follow_on_wheel(2.0, false), None);
    }

    #[test]
    fn keyboard_inspection_holds_or_resumes_follow_explicitly() {
        assert_eq!(log_follow_on_key(&Key::ArrowUp, true), Some(false));
        assert_eq!(log_follow_on_key(&Key::PageUp, true), Some(false));
        assert_eq!(log_follow_on_key(&Key::Home, true), Some(false));
        assert_eq!(log_follow_on_key(&Key::End, false), Some(true));
        assert_eq!(log_follow_on_key(&Key::End, true), None);
        assert_eq!(log_follow_on_key(&Key::ArrowDown, true), None);
    }

    #[test]
    fn tail_detection_uses_the_declared_tolerance_and_rejects_non_finite_metrics() {
        assert!(log_is_at_tail(900.0, 100.0, 1000.0, 0.0));
        assert!(!log_is_at_tail(800.0, 100.0, 1000.0, 0.0));
        assert!(log_is_at_tail(896.0, 100.0, 1000.0, 8.0));
        assert!(!log_is_at_tail(f64::NAN, 100.0, 1000.0, 8.0));
        assert!(!log_is_at_tail(0.0, f64::INFINITY, 1000.0, 8.0));
    }

    #[test]
    fn auto_scroll_script_targets_the_mounted_instance_and_does_not_run_effects() {
        let script = log_scroll_to_bottom_eval("met-log-instance-3");
        assert!(script.contains("[data-log-instance=\"met-log-instance-3\"]"));
        assert!(script.contains("root.scrollTop=root.scrollHeight"));
        assert!(!script.contains("fetch"));
        assert!(!script.contains("localStorage"));
    }

    #[test]
    fn a_follow_request_is_suppressed_only_for_the_same_snapshot() {
        let request = FollowRequest {
            generation: "gen-1".to_string(),
            follow: false,
        };

        assert!(follow_request_is_outstanding(Some(request.clone()), "gen-1", false));
        assert!(!follow_request_is_outstanding(Some(request.clone()), "gen-2", false));
        assert!(!follow_request_is_outstanding(Some(request), "gen-1", true));
        assert!(!follow_request_is_outstanding(None, "gen-1", false));
    }

    #[component]
    fn log_view_mount_harness() -> Element {
        rsx! { LogView { stream: LogStream::new("gen", 100), follow: false } }
    }

    #[test]
    fn the_log_view_mounts_without_queued_prop_sync_work() {
        let mut dom = VirtualDom::new(log_view_mount_harness);
        let edits = format!("{:?}", dom.rebuild_to_vec().edits);
        assert!(edits.contains("met-log-view"), "the log view did not render: {edits}");

        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        let idle = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
        assert!(idle.is_pending(), "the log view still has prop-sync effect work queued after mounting");
    }
}
