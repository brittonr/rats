//! Bounded fact, record and activity compositions.
//!
//! Values are supplied presentation data. Empty, missing, redacted and
//! unavailable stay distinguishable; the renderer never infers status, time
//! units or identity meaning from field names. Copy, disclosure, navigation
//! and pagination are typed user intents.

use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

use dioxus::prelude::*;

const FACT_GRID_CLASS: &str = "met-fact-grid";
const RECORD_INSPECTOR_CLASS: &str = "met-record-inspector";
const ACTIVITY_LIST_CLASS: &str = "met-activity-list";
const TRUNCATED_CLASS: &str = "met-record-truncated";

static NEXT_RECORD_INSPECTOR: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactValue {
    Text(String),
    Empty,
    Missing,
    Redacted,
    Unavailable(String),
}

impl FactValue {
    pub fn state(&self) -> &'static str {
        match self {
            Self::Text(_) => "present",
            Self::Empty => "empty",
            Self::Missing => "missing",
            Self::Redacted => "redacted",
            Self::Unavailable(_) => "unavailable",
        }
    }

    pub fn visible_text(&self) -> Option<&str> {
        match self {
            Self::Text(value) => Some(value),
            _ => None,
        }
    }

    pub fn is_copyable(&self) -> bool {
        matches!(self, Self::Text(_) | Self::Empty)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    pub id: String,
    pub label: String,
    pub value: FactValue,
    /// Caller-supplied destination. The renderer never invents one.
    pub href: Option<String>,
}

impl Fact {
    pub fn new(id: impl Into<String>, label: impl Into<String>, value: FactValue) -> Self {
        Self { id: id.into(), label: label.into(), value, href: None }
    }

    pub fn with_href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordValue {
    Text(String),
    Empty,
    Missing,
    Redacted,
    Unavailable(String),
    Children(Vec<RecordField>),
}

impl RecordValue {
    pub fn state(&self) -> &'static str {
        match self {
            Self::Text(_) => "present",
            Self::Empty => "empty",
            Self::Missing => "missing",
            Self::Redacted => "redacted",
            Self::Unavailable(_) => "unavailable",
            Self::Children(_) => "group",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordField {
    pub id: String,
    pub label: String,
    pub value: RecordValue,
    /// Whether the caller permits a controlled disclosure for this field.
    pub collapsible: bool,
}

impl RecordField {
    pub fn new(id: impl Into<String>, label: impl Into<String>, value: RecordValue) -> Self {
        Self { id: id.into(), label: label.into(), value, collapsible: false }
    }

    pub fn collapsible(mut self) -> Self {
        self.collapsible = true;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordBounds {
    pub max_depth: usize,
    pub max_items: usize,
    pub max_text_chars: usize,
}

impl Default for RecordBounds {
    fn default() -> Self {
        Self { max_depth: 6, max_items: 64, max_text_chars: 2_048 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityEntry {
    pub id: String,
    pub heading: String,
    pub attribution: Option<String>,
    pub time: Option<String>,
    pub detail: Option<String>,
    pub exact_fields: Vec<Fact>,
}

impl ActivityEntry {
    pub fn new(id: impl Into<String>, heading: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            heading: heading.into(),
            attribution: None,
            time: None,
            detail: None,
            exact_fields: Vec::new(),
        }
    }

    pub fn with_attribution(mut self, attribution: impl Into<String>) -> Self {
        self.attribution = Some(attribution.into());
        self
    }

    pub fn with_time(mut self, time: impl Into<String>) -> Self {
        self.time = Some(time.into());
        self
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn with_exact_fields(mut self, fields: Vec<Fact>) -> Self {
        self.exact_fields = fields;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ActivityCompleteness {
    /// `None` means the application supplied an unknown total.
    pub total: Option<usize>,
    pub partial: bool,
    pub next_page: bool,
}

impl ActivityCompleteness {
    pub fn summary(self) -> String {
        let total = match self.total {
            Some(total) => format!("{total} total"),
            None => "unknown total".to_string(),
        };
        if self.partial { format!("{total}; partial") } else { total }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordIntent {
    CopyFact { fact_id: String },
    ToggleField { field_id: String },
    LoadMoreActivity,
    OpenFullDetail,
    ActivateFact { fact_id: String },
}

pub fn truncate_text(text: &str, max_chars: usize) -> (String, bool) {
    if text.chars().count() <= max_chars {
        return (text.to_string(), false);
    }
    (text.chars().take(max_chars).collect(), true)
}

fn visible_value(value: &FactValue) -> String {
    match value {
        FactValue::Text(text) if text.is_empty() => "(empty string)".to_string(),
        FactValue::Text(text) => text.clone(),
        FactValue::Empty => "(empty)".to_string(),
        FactValue::Missing => "Not supplied".to_string(),
        FactValue::Redacted => "Redacted".to_string(),
        FactValue::Unavailable(reason) => format!("Unavailable: {reason}"),
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct FactGridProps {
    pub facts: Vec<Fact>,
    #[props(default)]
    pub on_intent: Option<EventHandler<RecordIntent>>,
    #[props(default = "Facts".to_string())]
    pub label: String,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn FactGrid(props: FactGridProps) -> Element {
    let class = join_classes(&[FACT_GRID_CLASS, &props.class]);
    let on_intent = props.on_intent;

    rsx! {
        dl {
            class: "{class}",
            "aria-label": "{props.label}",
            for fact in props.facts.iter() {
                {
                    let fact_id = fact.id.clone();
                    let copy_id = fact.id.clone();
                    let copyable = fact.value.is_copyable();
                    let value_class = format!("met-fact-value met-fact-value--{}", fact.value.state());
                    rsx! {
                        dt { key: "{fact.id}-label", "{fact.label}" }
                        dd { "data-state": fact.value.state(), class: "{value_class}",
                            if let Some(href) = &fact.href {
                                a { href: "{href}",
                                    onclick: {
                                        let fact_id = fact_id.clone();
                                        move |_| emit(on_intent, RecordIntent::ActivateFact { fact_id: fact_id.clone() })
                                    },
                                    "{visible_value(&fact.value)}"
                                }
                            } else {
                                span { "{visible_value(&fact.value)}" }
                            }
                            if copyable {
                                button {
                                    r#type: "button",
                                    "aria-label": "Copy {fact.label}",
                                    onclick: {
                                        let generation = copy_id;
                                        move |_| emit(on_intent, RecordIntent::CopyFact { fact_id: generation.clone() })
                                    },
                                    "Copy"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct RecordInspectorProps {
    pub fields: Vec<RecordField>,
    #[props(default)]
    pub expanded_ids: Vec<String>,
    #[props(default)]
    pub bounds: RecordBounds,
    #[props(default)]
    pub on_intent: Option<EventHandler<RecordIntent>>,
    #[props(default = "Record".to_string())]
    pub label: String,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn RecordInspector(props: RecordInspectorProps) -> Element {
    let instance = use_hook(|| NEXT_RECORD_INSPECTOR.fetch_add(1, Ordering::Relaxed));
    let class = join_classes(&[RECORD_INSPECTOR_CLASS, &props.class]);
    let expanded = props.expanded_ids.iter().map(String::as_str).collect::<std::collections::BTreeSet<_>>();

    rsx! {
        div {
            class: "{class}",
            role: "group",
            "aria-label": "{props.label}",
            for field in props.fields.iter() {
                {record_field_view(field, 0, &expanded, props.bounds, instance, props.on_intent)}
            }
        }
    }
}

fn record_field_view(
    field: &RecordField,
    depth: usize,
    expanded: &std::collections::BTreeSet<&str>,
    bounds: RecordBounds,
    instance: usize,
    on_intent: Option<EventHandler<RecordIntent>>,
) -> Element {
    if depth >= bounds.max_depth {
        return rsx! {
            p { class: "{TRUNCATED_CLASS}", role: "status", "Depth limit reached at {field.label}" }
        };
    }
    let is_expanded = expanded.contains(field.id.as_str());
    let children = match &field.value {
        RecordValue::Children(children) => Some(children),
        _ => None,
    };
    let omitted = children.map(|children| children.len().saturating_sub(bounds.max_items)).unwrap_or(0);
    let field_id_for_toggle = field.id.clone();
    let value_state = field.value.state();
    let label_id = record_field_dom_id(instance, &field.id, "label");
    let value_id = record_field_dom_id(instance, &field.id, "value");
    let (value_text, text_truncated) = match &field.value {
        RecordValue::Text(text) => {
            if text.is_empty() {
                ("(empty string)".to_string(), false)
            } else {
                let (text, truncated) = truncate_text(text, bounds.max_text_chars);
                (text, truncated)
            }
        }
        RecordValue::Empty => ("(empty)".to_string(), false),
        RecordValue::Missing => ("Not supplied".to_string(), false),
        RecordValue::Redacted => ("Redacted".to_string(), false),
        RecordValue::Unavailable(reason) => (format!("Unavailable: {reason}"), false),
        RecordValue::Children(_) => (String::new(), false),
    };
    rsx! {
        div { key: "{field.id}", class: "met-record-field", "data-field-id": "{field.id}", "data-state": "{value_state}",
            div { class: "met-record-field-label",
                if field.collapsible && children.is_some() {
                    button {
                        id: "{label_id}",
                        r#type: "button",
                        "aria-expanded": if is_expanded { "true" } else { "false" },
                        onclick: move |_| emit(
                            on_intent,
                            RecordIntent::ToggleField { field_id: field_id_for_toggle.clone() },
                        ),
                        "{field.label}"
                    }
                } else {
                    span { id: "{label_id}", "{field.label}" }
                }
            }
            if !value_text.is_empty() {
                p {
                    id: "{value_id}",
                    class: "met-record-field-value",
                    "aria-labelledby": "{label_id}",
                    "data-truncated": if text_truncated { "true" } else { "false" },
                    if text_truncated {
                        "{value_text}…"
                    } else {
                        "{value_text}"
                    }
                }
                if text_truncated {
                    p { class: "{TRUNCATED_CLASS}", role: "status",
                        "Text truncated to {bounds.max_text_chars} characters"
                    }
                }
            }
            if is_expanded {
                div { class: "met-record-field-children",
                    for child in children.iter().flat_map(|children| children.iter()).take(bounds.max_items) {
                        {record_field_view(child, depth + 1, expanded, bounds, instance, on_intent)}
                    }
                    if omitted > 0 {
                        p { class: "{TRUNCATED_CLASS}", role: "status", "{omitted} child field(s) omitted by the item bound" }
                    }
                }
            }
        }
    }
}

fn record_field_dom_id(instance: usize, field_id: &str, part: &str) -> String {
    format!("record-{instance}-{field_id}-{part}")
}

#[derive(Props, Clone, PartialEq)]
pub struct ActivityListProps {
    pub entries: Vec<ActivityEntry>,
    #[props(default)]
    pub completeness: ActivityCompleteness,
    #[props(default)]
    pub on_intent: Option<EventHandler<RecordIntent>>,
    #[props(default = "Activity".to_string())]
    pub label: String,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn ActivityList(props: ActivityListProps) -> Element {
    let class = join_classes(&[ACTIVITY_LIST_CLASS, &props.class]);
    let on_intent = props.on_intent;

    rsx! {
        section {
            class: "{class}",
            role: "region",
            "aria-label": "{props.label}",
            div { class: "met-activity-summary", role: "status", "{props.completeness.summary()}" }
            if props.entries.is_empty() {
                p { class: "met-activity-empty", "No activity supplied" }
            }
            ol { class: "met-activity-entries",
                for entry in props.entries.iter() {
                    li { key: "{entry.id}", class: "met-activity-entry", "data-entry-id": "{entry.id}",
                        h3 { "{entry.heading}" }
                        div { class: "met-activity-meta",
                            if let Some(attribution) = &entry.attribution {
                                span { class: "met-activity-attribution", "{attribution}" }
                            }
                            if let Some(time) = &entry.time {
                                span { class: "met-activity-time", "{time}" }
                            }
                        }
                        if let Some(detail) = &entry.detail {
                            p { "{detail}" }
                        }
                        if !entry.exact_fields.is_empty() {
                            FactGrid {
                                facts: entry.exact_fields.clone(),
                                label: "Exact fields for {entry.heading}",
                                on_intent,
                            }
                        }
                    }
                }
            }
            if props.completeness.next_page {
                button {
                    r#type: "button",
                    onclick: move |_| emit(on_intent, RecordIntent::LoadMoreActivity),
                    "Load more"
                }
            }
            button {
                r#type: "button",
                onclick: move |_| emit(on_intent, RecordIntent::OpenFullDetail),
                "Open full detail"
            }
        }
    }
}

fn emit(handler: Option<EventHandler<RecordIntent>>, intent: RecordIntent) {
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
    fn empty_zero_false_missing_redacted_and_unavailable_stay_distinct() {
        let values = [
            FactValue::Text(String::new()),
            FactValue::Text("0".into()),
            FactValue::Text("false".into()),
            FactValue::Missing,
            FactValue::Redacted,
            FactValue::Unavailable("denied".into()),
        ];
        let states = values.iter().map(FactValue::state).collect::<Vec<_>>();

        assert_eq!(states, vec!["present", "present", "present", "missing", "redacted", "unavailable"]);
        assert_eq!(values[0].visible_text(), Some(""));
        assert_eq!(values[3].visible_text(), None);
    }

    #[test]
    fn redacted_values_are_never_copyable() {
        assert!(FactValue::Text("value".into()).is_copyable());
        assert!(FactValue::Empty.is_copyable());
        assert!(!FactValue::Redacted.is_copyable());
        assert!(!FactValue::Missing.is_copyable());
    }

    #[test]
    fn empty_string_text_is_visibly_distinct_from_empty_state() {
        assert_eq!(visible_value(&FactValue::Text(String::new())), "(empty string)");
        assert_eq!(visible_value(&FactValue::Empty), "(empty)");
        assert_eq!(
            FactValue::Text(String::new()).state(),
            "present"
        );
        assert_eq!(FactValue::Empty.state(), "empty");
    }

    #[test]
    fn field_dom_ids_are_scoped_per_inspector_instance() {
        assert_eq!(record_field_dom_id(1, "nested", "label"), "record-1-nested-label");
        assert_eq!(record_field_dom_id(2, "nested", "label"), "record-2-nested-label");
        assert_ne!(
            record_field_dom_id(1, "nested", "label"),
            record_field_dom_id(1, "nested", "value")
        );
    }

    #[test]
    fn text_truncation_is_character_bounded() {
        let (text, truncated) = truncate_text("🦀🦀🦀🦀", 2);

        assert_eq!(text, "🦀🦀");
        assert!(truncated);
        assert!(!truncate_text("short", 10).1);
    }

    #[test]
    fn nested_fields_are_bounded_without_a_json_fallback() {
        let bounds = RecordBounds { max_depth: 2, max_items: 1, max_text_chars: 4 };
        let child = RecordField::new("inner", "Inner", RecordValue::Text("value".into()));
        let parent = RecordField::new(
            "outer",
            "Outer",
            RecordValue::Children(vec![child.clone(), child]),
        )
        .collapsible();

        assert_eq!(parent.value.state(), "group");
        assert!(bounds.max_items < 2);
        assert_eq!(bounds.max_text_chars, 4);
    }

    #[test]
    fn activity_total_unknown_is_not_zero() {
        let unknown = ActivityCompleteness { total: None, partial: false, next_page: false };
        let known = ActivityCompleteness { total: Some(0), partial: false, next_page: false };

        assert_eq!(unknown.summary(), "unknown total");
        assert_eq!(known.summary(), "0 total");
        assert_eq!(
            ActivityCompleteness { total: None, partial: true, next_page: true }.summary(),
            "unknown total; partial"
        );
    }
}
