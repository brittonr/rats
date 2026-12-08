//! Closed mounted-browser fixture for the production fact, record, activity and
//! peek views.
//!
//! The fixture owns selection, correlation, presentation and intent counters.
//! A late result for a prior selected subject is rejected by the caller
//! correlation and never replaces the current record.

use dioxus::prelude::*;
use met_widgets::ActivityCompleteness;
use met_widgets::ActivityEntry;
use met_widgets::ActivityList;
use met_widgets::Fact;
use met_widgets::FactGrid;
use met_widgets::FactValue;
use met_widgets::RecordBounds;
use met_widgets::RecordField;
use met_widgets::RecordInspector;
use met_widgets::RecordIntent;
use met_widgets::RecordValue;

use crate::record_peek::RecordPeek;
use crate::record_peek::RecordPeekRequest;
use crate::record_peek::RecordPeekSelection;
use crate::record_peek::RecordPeekState;

const RECORD_VIEWS_FIXTURE_ID: &str = "mounted-record-views.meteorite.v1";
const FIXTURE_BOUNDS: RecordBounds = RecordBounds {
    max_depth: 2,
    max_items: 1,
    max_text_chars: 12,
};

#[derive(Clone, PartialEq)]
struct PeekFixture {
    open: bool,
    selection: RecordPeekSelection,
    state: RecordPeekState,
    pending_a: Option<RecordPeekRequest>,
}

impl PeekFixture {
    fn closed() -> Self {
        Self {
            open: false,
            selection: RecordPeekSelection::new("run-a"),
            state: RecordPeekState::Loading,
            pending_a: None,
        }
    }

    fn open_loading(&mut self, subject: &str) {
        self.open = true;
        let request = self.selection.select(subject);
        if subject == "run-a" {
            self.pending_a = Some(request);
        }
        self.state = RecordPeekState::Loading;
    }

    fn open_state(&mut self, subject: &str, state: RecordPeekState) {
        self.open = true;
        self.selection.select(subject);
        self.state = state;
    }

    fn deliver(&mut self, request: &RecordPeekRequest) {
        if self.selection.accept_result(request) {
            let subject = request.subject_id.clone();
            self.state = RecordPeekState::Loaded {
                records: loaded_records(&subject),
                facts: loaded_facts(&subject),
            };
        }
    }
}

fn loaded_records(subject: &str) -> Vec<RecordField> {
    vec![
        RecordField::new("id", "Id", RecordValue::Text(subject.to_string())),
        RecordField::new("secret", "Secret", RecordValue::Redacted),
        RecordField::new("blank", "Blank", RecordValue::Empty),
        RecordField::new(
            "nested",
            "Nested",
            RecordValue::Children(vec![
                RecordField::new(
                    "deep",
                    "Deep",
                    RecordValue::Children(vec![RecordField::new("leaf", "Leaf", RecordValue::Text("exact".into()))]),
                ),
                RecordField::new("other", "Other", RecordValue::Text("omitted".into())),
            ]),
        )
        .collapsible(),
        RecordField::new("long", "Long", RecordValue::Text("l".repeat(40))),
    ]
}

fn loaded_facts(subject: &str) -> Vec<Fact> {
    vec![
        Fact::new("status", "Status", FactValue::Text("supplied".into())),
        Fact::new("subject", "Subject", FactValue::Text(subject.to_string())),
    ]
}

fn record_fields() -> Vec<RecordField> {
    vec![
        RecordField::new("id", "Id", RecordValue::Text("run-1".into())),
        RecordField::new("empty-string", "Empty string", RecordValue::Text(String::new())),
        RecordField::new("zero", "Zero", RecordValue::Text("0".into())),
        RecordField::new("flag", "Flag", RecordValue::Text("false".into())),
        RecordField::new("blank", "Blank", RecordValue::Empty),
        RecordField::new("missing", "Missing", RecordValue::Missing),
        RecordField::new("secret", "Secret", RecordValue::Redacted),
        RecordField::new("gone", "Gone", RecordValue::Unavailable("access denied".into())),
        RecordField::new("long", "Long", RecordValue::Text("l".repeat(40))),
        RecordField::new(
            "nested",
            "Nested",
            RecordValue::Children(vec![
                RecordField::new(
                    "deep",
                    "Deep",
                    RecordValue::Children(vec![RecordField::new("leaf", "Leaf", RecordValue::Text("exact".into()))]),
                ),
                RecordField::new("other", "Other", RecordValue::Text("omitted".into())),
            ]),
        )
        .collapsible(),
    ]
}

fn facts() -> Vec<Fact> {
    vec![
        Fact::new("empty-string", "Empty string", FactValue::Text(String::new())),
        Fact::new("zero", "Zero", FactValue::Text("0".into())),
        Fact::new("flag", "Flag", FactValue::Text("false".into())),
        Fact::new("blank", "Blank state", FactValue::Empty),
        Fact::new("missing", "Missing", FactValue::Missing),
        Fact::new("secret", "Secret", FactValue::Redacted),
        Fact::new("gone", "Gone", FactValue::Unavailable("access denied".into())),
        Fact::new("run", "Run", FactValue::Text("run-1".into())).with_href("#run-1"),
    ]
}

fn activity_entries() -> Vec<ActivityEntry> {
    vec![
        ActivityEntry::new("event-1", "Run queued")
            .with_attribution("worker-a")
            .with_time("12:00")
            .with_exact_fields(vec![Fact::new("seq", "Sequence", FactValue::Text("1".into()))]),
        ActivityEntry::new("event-2", "Run failed").with_detail("link error"),
    ]
}

fn light_facts() -> Vec<Fact> {
    vec![Fact::new("light", "Light", FactValue::Text("supplied".into()))]
}

fn dark_facts() -> Vec<Fact> {
    vec![Fact::new("dark", "Dark", FactValue::Text("supplied".into()))]
}

/// Mounts every record-view state with caller-owned selection and intents.
#[component]
pub fn BrowserMountedRecordViewsFixture() -> Element {
    let mut expanded = use_signal(|| vec!["nested".to_string(), "deep".to_string()]);
    let mut known_activity = use_signal(|| false);
    let mut peek = use_signal(PeekFixture::closed);
    let mut last_intent = use_signal(|| "none".to_string());
    let mut copy_count = use_signal(|| 0_usize);
    let mut navigation_count = use_signal(|| 0_usize);
    let mut load_more_count = use_signal(|| 0_usize);
    let mut detail_count = use_signal(|| 0_usize);
    let mut disclosure_count = use_signal(|| 0_usize);

    let intent_handler = EventHandler::new(move |intent: RecordIntent| match intent {
        RecordIntent::CopyFact { fact_id } => {
            copy_count += 1;
            last_intent.set(format!("copy:{fact_id}"));
        }
        RecordIntent::ToggleField { field_id } => {
            disclosure_count += 1;
            let mut ids = expanded.write();
            if let Some(index) = ids.iter().position(|id| id == &field_id) {
                ids.remove(index);
            } else {
                ids.push(field_id.clone());
            }
            last_intent.set(format!("toggle:{field_id}"));
        }
        RecordIntent::LoadMoreActivity => {
            load_more_count += 1;
            last_intent.set("load-more".to_string());
        }
        RecordIntent::OpenFullDetail => {
            detail_count += 1;
            last_intent.set("full-detail".to_string());
        }
        RecordIntent::ActivateFact { fact_id } => {
            navigation_count += 1;
            last_intent.set(format!("activate:{fact_id}"));
        }
    });

    let completeness = if known_activity() {
        ActivityCompleteness {
            total: Some(3),
            partial: false,
            next_page: false,
        }
    } else {
        ActivityCompleteness {
            total: None,
            partial: true,
            next_page: true,
        }
    };
    let peek_view = peek();
    let peek_state = peek_view.state.label();
    let peek_subject = peek_view.selection.subject_id().to_string();
    let peek_generation = peek_view.selection.generation();
    let peek_rejected = peek_view.selection.rejected_count();
    let peek_open = peek_view.open;

    rsx! {
        section {
            id: "mounted-record-views-runtime-fixture",
            "data-mounted-record-views-fixture": RECORD_VIEWS_FIXTURE_ID,
            "data-mounted-record-views-ready": "true",
            "data-mounted-record-views-last-intent": last_intent(),
            "data-mounted-record-views-copy-count": copy_count(),
            "data-mounted-record-views-navigation-count": navigation_count(),
            "data-mounted-record-views-load-more-count": load_more_count(),
            "data-mounted-record-views-detail-count": detail_count(),
            "data-mounted-record-views-disclosure-count": disclosure_count(),
            "data-mounted-record-views-peek-open": if peek_open { "true" } else { "false" },
            "data-mounted-record-views-peek-state": peek_state,
            "data-mounted-record-views-peek-subject": peek_subject,
            "data-mounted-record-views-peek-generation": peek_generation,
            "data-mounted-record-views-peek-rejected": peek_rejected,
            div { id: "mounted-record-views-facts",
                FactGrid {
                    facts: facts(),
                    label: "Mounted facts",
                    on_intent: Some(intent_handler),
                }
            }
            div { id: "mounted-record-views-inspector",
                RecordInspector {
                    fields: record_fields(),
                    expanded_ids: expanded(),
                    bounds: FIXTURE_BOUNDS,
                    label: "Mounted record",
                    on_intent: Some(intent_handler),
                }
            }
            div { id: "mounted-record-views-activity",
                ActivityList {
                    entries: activity_entries(),
                    completeness,
                    label: "Mounted activity",
                    on_intent: Some(intent_handler),
                }
            }
            button {
                id: "mounted-record-views-activity-toggle",
                r#type: "button",
                "data-record-views-action": "activity-known",
                onclick: move |_| known_activity.toggle(),
                "Toggle activity completeness"
            }
            div { id: "mounted-record-views-peek",
                button { r#type: "button", "data-record-views-action": "peek-loading",
                    onclick: move |_| {
                        let mut next = peek();
                        next.open_loading("run-a");
                        peek.set(next);
                    },
                    "Open loading peek"
                }
                button { r#type: "button", "data-record-views-action": "peek-loaded",
                    onclick: move |_| {
                        let mut next = peek();
                        next.open_state(
                            "run-a",
                            RecordPeekState::Loaded {
                                records: record_fields(),
                                facts: facts(),
                            },
                        );
                        peek.set(next);
                    },
                    "Open loaded peek"
                }
                button { r#type: "button", "data-record-views-action": "peek-empty",
                    onclick: move |_| {
                        let mut next = peek();
                        next.open_state("run-a", RecordPeekState::Empty);
                        peek.set(next);
                    },
                    "Open empty peek"
                }
                button { r#type: "button", "data-record-views-action": "peek-error",
                    onclick: move |_| {
                        let mut next = peek();
                        next.open_state("run-a", RecordPeekState::Error("denied".into()));
                        peek.set(next);
                    },
                    "Open error peek"
                }
                button { r#type: "button", "data-record-views-action": "peek-unavailable",
                    onclick: move |_| {
                        let mut next = peek();
                        next.open_state("run-a", RecordPeekState::Unavailable("gone".into()));
                        peek.set(next);
                    },
                    "Open unavailable peek"
                }
                button { r#type: "button", "data-record-views-action": "peek-select-b",
                    onclick: move |_| {
                        let mut next = peek();
                        let _ = next.selection.select("run-b");
                        next.state = RecordPeekState::Loading;
                        peek.set(next);
                    },
                    "Select subject B"
                }
                button { r#type: "button", "data-record-views-action": "peek-late-a",
                    onclick: move |_| {
                        let mut next = peek();
                        if let Some(request) = next.pending_a.clone() {
                            next.deliver(&request);
                        }
                        peek.set(next);
                    },
                    "Deliver late result for A"
                }
                button { r#type: "button", "data-record-views-action": "peek-current-b",
                    onclick: move |_| {
                        let mut next = peek();
                        let request = next.selection.request();
                        next.deliver(&request);
                        if matches!(next.state, RecordPeekState::Loaded { .. }) {
                            next.open = true;
                        }
                        peek.set(next);
                    },
                    "Deliver current result for B"
                }
                RecordPeek {
                    open: peek_open,
                    subject_label: peek_subject.clone(),
                    subject_id: peek_subject.clone(),
                    state: peek_view.state.clone(),
                    expanded_ids: expanded(),
                    bounds: FIXTURE_BOUNDS,
                    on_close: move |_| {
                        let mut next = peek();
                        next.open = false;
                        peek.set(next);
                    },
                    on_full_detail: Some(EventHandler::new(move |_| {
                        detail_count += 1;
                        last_intent.set("full-detail".to_string());
                    })),
                    on_intent: Some(intent_handler),
                }
            }
            div {
                id: "mounted-record-views-light",
                style: "color-scheme: light; color: rgb(17, 17, 17); background: rgb(255, 255, 255);",
                span { "data-presentation-probe": "light", "light probe" }
                FactGrid { facts: light_facts(), label: "Light presentation facts" }
            }
            div {
                id: "mounted-record-views-dark",
                style: "color-scheme: dark; color: rgb(238, 238, 238); background: rgb(17, 17, 17);",
                span { "data-presentation-probe": "dark", "dark probe" }
                FactGrid { facts: dark_facts(), label: "Dark presentation facts" }
            }
            div { id: "mounted-record-views-narrow", style: "width: 320px;",
                span { "data-presentation-probe": "narrow", "narrow probe" }
                RecordInspector {
                    fields: vec![
                        RecordField::new("narrow", "Narrow", RecordValue::Text("value".into())),
                        RecordField::new("narrow-long", "Narrow long", RecordValue::Text("n".repeat(40))),
                        RecordField::new(
                            "narrow-nested",
                            "Narrow nested",
                            RecordValue::Children(vec![RecordField::new(
                                "narrow-leaf",
                                "Narrow leaf",
                                RecordValue::Text("leaf".into()),
                            )]),
                        )
                        .collapsible(),
                    ],
                    bounds: FIXTURE_BOUNDS,
                    label: "Narrow record",
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_result_for_prior_subject_is_rejected_by_the_fixture_caller() {
        let mut peek = PeekFixture::closed();
        peek.open_loading("run-a");
        let _ = peek.selection.select("run-b");
        let late = peek.pending_a.clone().expect("late request");
        peek.deliver(&late);

        assert_eq!(peek.selection.rejected_count(), 1);
        assert_eq!(peek.selection.subject_id(), "run-b");
        assert!(matches!(peek.state, RecordPeekState::Loading));
    }

    #[test]
    fn current_result_for_the_selected_subject_is_accepted() {
        let mut peek = PeekFixture::closed();
        peek.open_loading("run-a");
        let current = peek.selection.request();
        peek.deliver(&current);

        assert_eq!(peek.selection.rejected_count(), 0);
        assert!(matches!(
            peek.state,
            RecordPeekState::Loaded { ref facts, .. } if !facts.is_empty()
        ));
    }
}
