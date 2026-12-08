//! Controlled record peek composed from the existing modal shell and the
//! bounded record/fact views. The application supplies the selected subject,
//! loading/result state and correlation identity; late results for a replaced
//! subject are rejected by the caller, not guessed here.

use dioxus::prelude::*;
use met_widgets::Fact;
use met_widgets::FactGrid;
use met_widgets::RecordBounds;
use met_widgets::RecordField;
use met_widgets::RecordInspector;
use met_widgets::RecordIntent;

use crate::modal::ModalShell;
use crate::modal::ModalSize;

const PEEK_CLASS: &str = "met-record-peek";

#[derive(Debug, Clone, PartialEq)]
pub enum RecordPeekState {
    Loading,
    Loaded { records: Vec<RecordField>, facts: Vec<Fact> },
    Empty,
    Error(String),
    Unavailable(String),
}

impl RecordPeekState {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Loading => "loading",
            Self::Loaded { .. } => "loaded",
            Self::Empty => "empty",
            Self::Error(_) => "error",
            Self::Unavailable(_) => "unavailable",
        }
    }
}

/// A result request correlated with the selection that issued it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordPeekRequest {
    pub subject_id: String,
    pub generation: u64,
}

/// Caller-owned selection correlation for a record peek.
///
/// Every selection increments the generation, so a late result for a prior
/// selected subject (or an earlier load of the same subject) is rejected
/// instead of replacing the current record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordPeekSelection {
    subject_id: String,
    generation: u64,
    rejected: usize,
}

impl RecordPeekSelection {
    pub fn new(subject_id: impl Into<String>) -> Self {
        Self { subject_id: subject_id.into(), generation: 1, rejected: 0 }
    }

    /// Selects a subject and returns the request identity a result must carry.
    pub fn select(&mut self, subject_id: impl Into<String>) -> RecordPeekRequest {
        self.generation = self.generation.saturating_add(1);
        self.subject_id = subject_id.into();
        self.request()
    }

    pub fn request(&self) -> RecordPeekRequest {
        RecordPeekRequest {
            subject_id: self.subject_id.clone(),
            generation: self.generation,
        }
    }

    pub fn subject_id(&self) -> &str {
        &self.subject_id
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn rejected_count(&self) -> usize {
        self.rejected
    }

    pub fn is_current(&self, request: &RecordPeekRequest) -> bool {
        request.generation == self.generation && request.subject_id == self.subject_id
    }

    /// Accepts a result only for the current subject and generation. Rejected
    /// results are counted and never applied by the caller.
    pub fn accept_result(&mut self, request: &RecordPeekRequest) -> bool {
        if self.is_current(request) {
            true
        } else {
            self.rejected = self.rejected.saturating_add(1);
            false
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct RecordPeekProps {
    pub open: bool,
    /// Caller-supplied selected subject label.
    pub subject_label: String,
    /// Opaque correlation identity for the selected subject.
    #[props(default)]
    pub subject_id: String,
    pub state: RecordPeekState,
    #[props(default)]
    pub expanded_ids: Vec<String>,
    #[props(default)]
    pub bounds: RecordBounds,
    pub on_close: EventHandler<()>,
    #[props(default)]
    pub on_full_detail: Option<EventHandler<()>>,
    #[props(default)]
    pub on_intent: Option<EventHandler<RecordIntent>>,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn RecordPeek(props: RecordPeekProps) -> Element {
    let class = join_classes(&[PEEK_CLASS, &props.class]);
    let on_intent = props.on_intent;
    let subject_label = props.subject_label.clone();
    let subject_id = props.subject_id.clone();
    let state = props.state.clone();
    let expanded_ids = props.expanded_ids.clone();
    let bounds = props.bounds;
    let on_close = props.on_close;
    let on_full_detail = props.on_full_detail;

    rsx! {
        ModalShell {
            open: props.open,
            title: Some(subject_label),
            size: ModalSize::Large,
            onclose: move |_| on_close.call(()),
            class: "{class}",
            div { "data-subject-id": "{subject_id}", class: "met-record-peek-body",
                match &state {
                    RecordPeekState::Loading => rsx! {
                        p { role: "status", "Loading record" }
                    },
                    RecordPeekState::Empty => rsx! {
                        p { role: "status", "No record supplied for this subject" }
                    },
                    RecordPeekState::Error(reason) => rsx! {
                        p { role: "alert", "Record unavailable: {reason}" }
                    },
                    RecordPeekState::Unavailable(reason) => rsx! {
                        p { role: "alert", "Record not available: {reason}" }
                    },
                    RecordPeekState::Loaded { records, facts } => rsx! {
                        if !facts.is_empty() {
                            FactGrid { facts: facts.clone(), label: "Subject facts", on_intent }
                        }
                        if !records.is_empty() {
                            RecordInspector {
                                fields: records.clone(),
                                expanded_ids: expanded_ids.clone(),
                                bounds,
                                label: "Record details",
                                on_intent,
                            }
                        }
                    },
                }
                if let Some(on_full_detail) = on_full_detail {
                    button {
                        r#type: "button",
                        onclick: move |_| on_full_detail.call(()),
                        "Open full detail"
                    }
                }
            }
        }
    }
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_remain_distinct_including_empty_and_unavailable() {
        assert_eq!(RecordPeekState::Loading.label(), "loading");
        assert_eq!(RecordPeekState::Empty.label(), "empty");
        assert_eq!(RecordPeekState::Error("denied".into()).label(), "error");
        assert_eq!(RecordPeekState::Unavailable("gone".into()).label(), "unavailable");
        assert_eq!(
            RecordPeekState::Loaded { records: vec![], facts: vec![] }.label(),
            "loaded"
        );
    }

    #[test]
    fn late_results_for_a_prior_subject_are_rejected() {
        let mut selection = RecordPeekSelection::new("run-a");
        let late = selection.request();
        let current = selection.select("run-b");

        assert!(!selection.accept_result(&late));
        assert_eq!(selection.rejected_count(), 1);
        assert!(selection.accept_result(&current));
        assert_eq!(selection.rejected_count(), 1);
    }

    #[test]
    fn reloading_the_same_subject_rejects_an_earlier_generation() {
        let mut selection = RecordPeekSelection::new("run-a");
        let first = selection.request();
        let second = selection.select("run-a");

        assert_ne!(first.generation, second.generation);
        assert!(!selection.accept_result(&first));
        assert!(selection.accept_result(&second));
        assert_eq!(selection.subject_id(), "run-a");
    }

    #[test]
    fn loaded_peek_preserves_the_supplied_list_content() {
        use met_widgets::FactValue;
        use met_widgets::RecordValue;

        let records = vec![
            RecordField::new("id", "Id", RecordValue::Text("run-1".into())),
            RecordField::new("secret", "Secret", RecordValue::Redacted),
            RecordField::new("nested", "Nested", RecordValue::Empty),
        ];
        let facts = vec![
            Fact::new("zero", "Zero", FactValue::Text("0".into())),
            Fact::new("missing", "Missing", FactValue::Missing),
        ];
        let state = RecordPeekState::Loaded { records: records.clone(), facts: facts.clone() };

        let RecordPeekState::Loaded { records: peek_records, facts: peek_facts } = &state else {
            panic!("loaded state expected");
        };
        assert_eq!(peek_records, &records);
        assert_eq!(peek_facts, &facts);
    }
}
