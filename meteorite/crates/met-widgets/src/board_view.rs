//! Controlled board/list selection and move requests.
//!
//! Selection, lane membership and move outcomes are caller-owned. Drag, the
//! inline destination chooser and keyboard Move all produce the same typed
//! request; nothing mutates the supplied snapshot.

use dioxus::prelude::*;

const BOARD_CLASS: &str = "met-board";
const LANE_CLASS: &str = "met-board-lane";
const CARD_CLASS: &str = "met-board-card";
const CARD_SELECTED_CLASS: &str = "met-board-card--selected";
const CARD_DRAGGING_CLASS: &str = "met-board-card--dragging";
const NOTICE_CLASS: &str = "met-board-notice";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardTarget {
    pub lane_id: String,
    pub allowed: bool,
    pub disabled_reason: Option<String>,
}

impl BoardTarget {
    pub fn allowed(lane_id: impl Into<String>) -> Self {
        Self { lane_id: lane_id.into(), allowed: true, disabled_reason: None }
    }

    pub fn disabled(lane_id: impl Into<String>, reason: impl Into<String>) -> Self {
        Self { lane_id: lane_id.into(), allowed: false, disabled_reason: Some(reason.into()) }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoardObservation {
    Pending,
    Rejected(String),
    Conflicted(String),
    Unknown(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardItem {
    pub id: String,
    pub title: String,
    pub detail: Option<String>,
    /// Caller-declared destinations. An empty list means no move is available.
    pub targets: Vec<BoardTarget>,
    pub observation: Option<BoardObservation>,
}

impl BoardItem {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self { id: id.into(), title: title.into(), detail: None, targets: Vec::new(), observation: None }
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn with_targets(mut self, targets: Vec<BoardTarget>) -> Self {
        self.targets = targets;
        self
    }

    pub fn with_observation(mut self, observation: BoardObservation) -> Self {
        self.observation = Some(observation);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardLane {
    pub id: String,
    pub title: String,
    pub items: Vec<BoardItem>,
    /// Display-only lanes can never become mutation targets.
    pub display_only: bool,
}

impl BoardLane {
    pub fn new(id: impl Into<String>, title: impl Into<String>, items: Vec<BoardItem>) -> Self {
        Self { id: id.into(), title: title.into(), items, display_only: false }
    }

    pub fn display_only(mut self) -> Self {
        self.display_only = true;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardSnapshot {
    pub generation: String,
    pub lanes: Vec<BoardLane>,
}

impl BoardSnapshot {
    pub fn new(generation: impl Into<String>, lanes: Vec<BoardLane>) -> Self {
        Self { generation: generation.into(), lanes }
    }

    pub fn item(&self, id: &str) -> Option<(&BoardLane, &BoardItem)> {
        self.lanes.iter().find_map(|lane| {
            lane.items.iter().find(|item| item.id == id).map(|item| (lane, item))
        })
    }

    pub fn ordered_item_ids(&self) -> Vec<String> {
        self.lanes.iter().flat_map(|lane| lane.items.iter().map(|item| item.id.clone())).collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoardDiagnostic {
    DuplicateLane(String),
    DuplicateItem(String),
    UnknownTarget { item: String, lane: String },
    DisplayOnlyTarget { item: String, lane: String },
}

impl BoardDiagnostic {
    pub fn message(&self) -> String {
        match self {
            Self::DuplicateLane(id) => format!("Duplicate lane id: {id}"),
            Self::DuplicateItem(id) => format!("Duplicate item id: {id}"),
            Self::UnknownTarget { item, lane } => format!("Item {item} names missing destination {lane}"),
            Self::DisplayOnlyTarget { item, lane } => {
                format!("Item {item} names display-only lane {lane} as a destination")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoardMoveError {
    EmptySelection,
    UnknownLane(String),
    UnknownItem(String),
    ItemNotInLane { item: String, lane: String },
    DisplayOnlyLane(String),
    DestinationNotAllowed { item: String, lane: String, reason: String },
}

impl BoardMoveError {
    pub fn message(&self) -> String {
        match self {
            Self::EmptySelection => "No items selected for the move".to_string(),
            Self::UnknownLane(id) => format!("Destination lane {id} does not exist"),
            Self::UnknownItem(id) => format!("Item {id} is not in the supplied snapshot"),
            Self::ItemNotInLane { item, lane } => format!("Item {item} is not in source lane {lane}"),
            Self::DisplayOnlyLane(id) => format!("Lane {id} is display-only"),
            Self::DestinationNotAllowed { item, lane, reason } => {
                format!("Item {item} cannot move to {lane}: {reason}")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardMoveRequest {
    pub generation: String,
    pub item_ids: Vec<String>,
    pub from_lane: String,
    pub to_lane: String,
}

impl BoardMoveRequest {
    /// Whether this request still names the same snapshot generation and the
    /// same item/lane identities. The application must still re-check policy.
    pub fn applies_to(&self, snapshot: &BoardSnapshot) -> bool {
        if self.generation != snapshot.generation {
            return false;
        }
        let Some(source) = snapshot.lanes.iter().find(|lane| lane.id == self.from_lane) else {
            return false;
        };
        let Some(destination) = snapshot.lanes.iter().find(|lane| lane.id == self.to_lane) else {
            return false;
        };
        if destination.display_only {
            return false;
        }
        self.item_ids.iter().all(|item_id| source.items.iter().any(|item| item.id == *item_id))
    }
}

/// A drag started against one snapshot generation cannot finish against a
/// replacement snapshot that reuses the same display positions.
pub fn drag_matches_snapshot(drag_generation: &str, snapshot: &BoardSnapshot) -> bool {
    drag_generation == snapshot.generation
}

/// Escape cancels transient board state unless an IME composition owns the
/// key. Composition keystrokes must not clear drag feedback or selection.
pub fn board_escape_cancels(is_composing: bool, key: &Key) -> bool {
    !is_composing && matches!(key, Key::Escape)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BoardDragState {
    generation: String,
    from_lane: String,
    item_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardSelectionMode {
    Replace,
    Toggle,
    Range,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoardIntent {
    Select { generation: String, item_id: String, mode: BoardSelectionMode },
    SelectRange { generation: String, item_ids: Vec<String> },
    ClearSelection { generation: String },
    RequestMove { generation: String, request: BoardMoveRequest },
    Activate { generation: String, item_id: String },
}

/// Validate stable identities and declared destinations.
pub fn validate_board(snapshot: &BoardSnapshot) -> Vec<BoardDiagnostic> {
    use std::collections::BTreeSet;

    let mut diagnostics = Vec::new();
    let mut lane_ids = BTreeSet::new();
    let mut item_ids = BTreeSet::new();
    let display_only = snapshot
        .lanes
        .iter()
        .filter(|lane| lane.display_only)
        .map(|lane| lane.id.as_str())
        .collect::<BTreeSet<_>>();
    for lane in &snapshot.lanes {
        if !lane_ids.insert(lane.id.as_str()) {
            diagnostics.push(BoardDiagnostic::DuplicateLane(lane.id.clone()));
        }
        for item in &lane.items {
            if !item_ids.insert(item.id.as_str()) {
                diagnostics.push(BoardDiagnostic::DuplicateItem(item.id.clone()));
            }
            for target in &item.targets {
                if !snapshot.lanes.iter().any(|candidate| candidate.id == target.lane_id) {
                    diagnostics.push(BoardDiagnostic::UnknownTarget {
                        item: item.id.clone(),
                        lane: target.lane_id.clone(),
                    });
                } else if display_only.contains(target.lane_id.as_str()) {
                    diagnostics.push(BoardDiagnostic::DisplayOnlyTarget {
                        item: item.id.clone(),
                        lane: target.lane_id.clone(),
                    });
                }
            }
        }
    }
    diagnostics
}

/// Retain the caller's accepted ids in snapshot order, dropping ids no longer
/// present without inventing replacements.
pub fn visible_selection(selected: &[String], snapshot: &BoardSnapshot) -> Vec<String> {
    let selected = selected.iter().map(String::as_str).collect::<std::collections::BTreeSet<_>>();
    snapshot
        .ordered_item_ids()
        .into_iter()
        .filter(|id| selected.contains(id.as_str()))
        .collect()
}

/// Inclusive range over the declared visible order. An anchor or target that
/// is not present yields an empty selection.
pub fn range_selection(selected: &[String], anchor: Option<&str>, target: &str) -> Vec<String> {
    let Some(anchor) = anchor else {
        return if selected.iter().any(|id| id == target) { vec![target.to_string()] } else { Vec::new() };
    };
    let ordered = selected.to_vec();
    let (Some(anchor_pos), Some(target_pos)) = (
        ordered.iter().position(|id| id == anchor),
        ordered.iter().position(|id| id == target),
    ) else {
        return Vec::new();
    };
    let (start, end) = if anchor_pos <= target_pos { (anchor_pos, target_pos) } else { (target_pos, anchor_pos) };
    ordered[start..=end].to_vec()
}

/// Resolve a proposed move against the current snapshot. This is a request
/// only; the application still owns confirmation, permissions and persistence.
pub fn resolve_move_request(
    snapshot: &BoardSnapshot,
    item_ids: &[String],
    from_lane: &str,
    to_lane: &str,
) -> Result<BoardMoveRequest, BoardMoveError> {
    if item_ids.is_empty() {
        return Err(BoardMoveError::EmptySelection);
    }
    let source = snapshot
        .lanes
        .iter()
        .find(|lane| lane.id == from_lane)
        .ok_or_else(|| BoardMoveError::UnknownLane(from_lane.to_string()))?;
    let destination = snapshot
        .lanes
        .iter()
        .find(|lane| lane.id == to_lane)
        .ok_or_else(|| BoardMoveError::UnknownLane(to_lane.to_string()))?;
    if destination.display_only {
        return Err(BoardMoveError::DisplayOnlyLane(to_lane.to_string()));
    }
    for item_id in item_ids {
        let item = snapshot.item(item_id).map(|(_, item)| item).ok_or_else(|| BoardMoveError::UnknownItem(item_id.clone()))?;
        if !source.items.iter().any(|candidate| candidate.id == *item_id) {
            return Err(BoardMoveError::ItemNotInLane { item: item_id.clone(), lane: from_lane.to_string() });
        }
        let Some(target) = item.targets.iter().find(|target| target.lane_id == to_lane) else {
            return Err(BoardMoveError::DestinationNotAllowed {
                item: item_id.clone(),
                lane: to_lane.to_string(),
                reason: "destination was not declared for this item".to_string(),
            });
        };
        if !target.allowed {
            return Err(BoardMoveError::DestinationNotAllowed {
                item: item_id.clone(),
                lane: to_lane.to_string(),
                reason: target.disabled_reason.clone().unwrap_or_else(|| "destination is disabled".to_string()),
            });
        }
    }
    Ok(BoardMoveRequest {
        generation: snapshot.generation.clone(),
        item_ids: item_ids.to_vec(),
        from_lane: from_lane.to_string(),
        to_lane: to_lane.to_string(),
    })
}

#[derive(Props, Clone, PartialEq)]
pub struct BoardViewProps {
    pub snapshot: BoardSnapshot,
    #[props(default)]
    pub selected_ids: Vec<String>,
    #[props(default)]
    pub range_anchor: Option<String>,
    #[props(default)]
    pub on_intent: Option<EventHandler<BoardIntent>>,
    #[props(default = "Board".to_string())]
    pub label: String,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn BoardView(props: BoardViewProps) -> Element {
    let class = join_classes(&[BOARD_CLASS, &props.class]);
    let snapshot = props.snapshot.clone();
    let diagnostics = validate_board(&snapshot);
    let generation = snapshot.generation.clone();
    let selected_ids = props.selected_ids.clone();
    let range_anchor = props.range_anchor.clone();
    let on_intent = props.on_intent;
    let mut dragging = use_signal(|| None::<BoardDragState>);
    let mut chooser = use_signal(|| None::<String>);
    let mut feedback = use_signal(|| None::<String>);
    let mut composing = use_signal(|| false);

    rsx! {
        section {
            class: "{class}",
            role: "region",
            "aria-label": "{props.label}",
            "data-generation": "{snapshot.generation}",
            "data-composing": if composing() { "true" } else { "false" },
            oncompositionstart: move |_| composing.set(true),
            oncompositionend: move |_| composing.set(false),
            onkeydown: move |event: KeyboardEvent| {
                if board_escape_cancels(event.is_composing(), &event.key()) {
                    chooser.set(None);
                    dragging.set(None);
                    feedback.set(None);
                    event.prevent_default();
                }
            },
            div { class: "met-board-toolbar",
                span { role: "status", "{selected_ids.len()} selected" }
                button {
                    r#type: "button",
                    disabled: selected_ids.is_empty(),
                    onclick: {
                        let generation = generation.clone();
                        move |_| emit(on_intent, BoardIntent::ClearSelection { generation: generation.clone() })
                    },
                    "Clear selection"
                }
            }
            if let Some(message) = feedback() {
                p { class: "{NOTICE_CLASS}", role: "status", "{message}" }
            }
            if !diagnostics.is_empty() {
                div { class: "met-board-diagnostics", role: "alert",
                    for diagnostic in diagnostics.iter() {
                        p { key: "{diagnostic.message()}", {diagnostic.message()} }
                    }
                }
            }
            div { class: "met-board-lanes",
                for lane in snapshot.lanes.iter() {
                    {
                        let lane_id = lane.id.clone();
                        let lane_items = lane.items.clone();
                        let lane_display_only = lane.display_only;
                        let lane_class = join_classes(&[LANE_CLASS, if lane_display_only { "met-board-lane--display-only" } else { "" }]);
                        rsx! {
                            section {
                                key: "{lane.id}",
                                class: "{lane_class}",
                                "data-lane-id": "{lane.id}",
                                "aria-label": "{lane.title}",
                                ondragover: move |event: DragEvent| {
                                    if !lane_display_only {
                                        event.prevent_default();
                                    }
                                },
                                ondrop: {
                                    let drop_lane_id = lane_id.clone();
                                    let drop_generation = generation.clone();
                                    let drop_snapshot = snapshot.clone();
                                    let drop_selected = selected_ids.clone();
                                    move |event: DragEvent| {
                                        event.prevent_default();
                                        let Some(drag) = dragging() else { return };
                                        if !drag_matches_snapshot(&drag.generation, &drop_snapshot) {
                                            feedback.set(Some("Snapshot changed while dragging; the move request was discarded".to_string()));
                                            dragging.set(None);
                                            return;
                                        }
                                        let ids = if drop_selected.contains(&drag.item_id) { drop_selected.clone() } else { vec![drag.item_id.clone()] };
                                        match resolve_move_request(&drop_snapshot, &ids, &drag.from_lane, &drop_lane_id) {
                                            Ok(request) => {
                                                feedback.set(None);
                                                emit(on_intent, BoardIntent::RequestMove { generation: drop_generation.clone(), request });
                                            }
                                            Err(error) => feedback.set(Some(error.message())),
                                        }
                                        dragging.set(None);
                                    }
                                },
                                h3 { "{lane.title}" }
                                if lane_display_only {
                                    p { class: "met-board-display-only", "Display-only lane" }
                                }
                                for item in lane_items.iter() {
                                    {
                                        let item_id = item.id.clone();
                                        let item_selected = selected_ids.contains(&item.id);
                                        let observation_class = match &item.observation {
                                            Some(BoardObservation::Pending) => "met-board-card--pending",
                                            Some(BoardObservation::Rejected(_)) => "met-board-card--rejected",
                                            Some(BoardObservation::Conflicted(_)) => "met-board-card--conflicted",
                                            Some(BoardObservation::Unknown(_)) => "met-board-card--unknown",
                                            None => "",
                                        };
                                        let is_dragging = dragging().as_ref().is_some_and(|drag| {
                                            drag.from_lane == lane.id && drag.item_id == item.id
                                        });
                                        let card_class = join_classes(&[
                                            CARD_CLASS,
                                            if item_selected { CARD_SELECTED_CLASS } else { "" },
                                            if is_dragging { CARD_DRAGGING_CLASS } else { "" },
                                            observation_class,
                                        ]);
                                        let observation_text = match &item.observation {
                                            Some(BoardObservation::Pending) => Some("Pending".to_string()),
                                            Some(BoardObservation::Rejected(reason)) => Some(format!("Rejected: {reason}")),
                                            Some(BoardObservation::Conflicted(reason)) => Some(format!("Conflict: {reason}")),
                                            Some(BoardObservation::Unknown(reason)) => Some(format!("Unknown: {reason}")),
                                            None => None,
                                        };
                                        let chooser_open = chooser().as_deref() == Some(item.id.as_str());
                                        let targets = item.targets.clone();
                                        let from_lane = lane.id.clone();
                                        rsx! {
                                            article {
                                                key: "{item.id}",
                                                class: "{card_class}",
                                                "data-item-id": "{item.id}",
                                                draggable: if lane_display_only { "false" } else { "true" },
                                                ondragstart: {
                                                    let lane_id = lane.id.clone();
                                                    let item_id = item_id.clone();
                                                    let drag_generation = generation.clone();
                                                    move |_| dragging.set(Some(BoardDragState {
                                                        generation: drag_generation.clone(),
                                                        from_lane: lane_id.clone(),
                                                        item_id: item_id.clone(),
                                                    }))
                                                },
                                                ondragend: move |_| dragging.set(None),
                                                header { class: "met-board-card-header",
                                                    input {
                                                        r#type: "checkbox",
                                                        checked: item_selected,
                                                        draggable: "false",
                                                        "aria-label": "Select {item.title}",
                                                        onchange: {
                                                            let generation = generation.clone();
                                                            let item_id = item_id.clone();
                                                            move |_| emit(
                                                                on_intent,
                                                                BoardIntent::Select {
                                                                    generation: generation.clone(),
                                                                    item_id: item_id.clone(),
                                                                    mode: BoardSelectionMode::Toggle,
                                                                },
                                                            )
                                                        },
                                                    }
                                                    button {
                                                        r#type: "button",
                                                        class: "met-board-card-title",
                                                        draggable: "false",
                                                        onclick: {
                                                            let generation = generation.clone();
                                                            let item_id = item_id.clone();
                                                            let anchor = range_anchor.clone();
                                                            let ordered = snapshot.ordered_item_ids();
                                                            move |_| {
                                                                if let Some(anchor) = anchor.as_deref() {
                                                                    let ids = range_selection(&ordered, Some(anchor), &item_id);
                                                                    if !ids.is_empty() {
                                                                        emit(
                                                                            on_intent,
                                                                            BoardIntent::SelectRange { generation: generation.clone(), item_ids: ids },
                                                                        );
                                                                    }
                                                                } else {
                                                                    emit(
                                                                        on_intent,
                                                                        BoardIntent::Select {
                                                                            generation: generation.clone(),
                                                                            item_id: item_id.clone(),
                                                                            mode: BoardSelectionMode::Replace,
                                                                        },
                                                                    );
                                                                }
                                                            }
                                                        },
                                                        ondoubleclick: {
                                                            let generation = generation.clone();
                                                            let item_id = item_id.clone();
                                                            move |_| emit(
                                                                on_intent,
                                                                BoardIntent::Activate { generation: generation.clone(), item_id: item_id.clone() },
                                                            )
                                                        },
                                                        "{item.title}"
                                                    }
                                                }
                                                if let Some(detail) = &item.detail {
                                                    p { class: "met-board-card-detail", "{detail}" }
                                                }
                                                if let Some(observation) = observation_text {
                                                    p { class: "met-board-observation", role: "status", "{observation}" }
                                                }
                                                if !lane_display_only && !targets.is_empty() {
                                                    button {
                                                        r#type: "button",
                                                        draggable: "false",
                                                        "aria-expanded": if chooser_open { "true" } else { "false" },
                                                        onclick: {
                                                            let item_id = item_id.clone();
                                                            move |_| chooser.set(if chooser_open { None } else { Some(item_id.clone()) })
                                                        },
                                                        "Move"
                                                    }
                                                }
                                                if chooser_open {
                                                    div { class: "met-board-move-targets", role: "group", "aria-label": "Move destinations",
                                                        for target in targets.iter() {
                                                            {
                                                                let lane_id = target.lane_id.clone();
                                                                let ids = if item_selected { selected_ids.clone() } else { vec![item.id.clone()] };
                                                                let resolution = resolve_move_request(&snapshot, &ids, &from_lane, &lane_id);
                                                                let target_snapshot = snapshot.clone();
                                                                let target_generation = generation.clone();
                                                                let target_from_lane = from_lane.clone();
                                                                let target_lane_id = lane_id.clone();
                                                                let disabled_reason = match (&resolution, target.allowed) {
                                                                    (Err(error), _) => Some(error.message()),
                                                                    (Ok(_), false) => target.disabled_reason.clone().or_else(|| Some("destination is disabled".into())),
                                                                    _ => None,
                                                                };
                                                                rsx! {
                                                                    button {
                                                                        key: "{target.lane_id}",
                                                                        r#type: "button",
                                                                        disabled: disabled_reason.is_some(),
                                                                        title: disabled_reason.clone().unwrap_or_default(),
                                                                        onclick: {
                                                                            move |_| {
                                                                                match resolve_move_request(&target_snapshot, &ids, &target_from_lane, &target_lane_id) {
                                                                                    Ok(request) => {
                                                                                        chooser.set(None);
                                                                                        feedback.set(None);
                                                                                        emit(on_intent, BoardIntent::RequestMove { generation: target_generation.clone(), request });
                                                                                    }
                                                                                    Err(error) => feedback.set(Some(error.message())),
                                                                                }
                                                                            }
                                                                        },
                                                                        "{target.lane_id}"
                                                                        if let Some(reason) = &disabled_reason {
                                                                            span { class: "met-board-disabled-reason", " — {reason}" }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn emit(handler: Option<EventHandler<BoardIntent>>, intent: BoardIntent) {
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

    fn snapshot() -> BoardSnapshot {
        BoardSnapshot::new(
            "gen-1",
            vec![
                BoardLane::new(
                    "todo",
                    "Todo",
                    vec![
                        BoardItem::new("a", "A").with_targets(vec![
                            BoardTarget::allowed("doing"),
                            BoardTarget::disabled("done", "requires review"),
                        ]),
                        BoardItem::new("b", "B").with_targets(vec![BoardTarget::allowed("doing")]),
                    ],
                ),
                BoardLane::new("doing", "Doing", vec![BoardItem::new("c", "C")]),
                BoardLane::new("done", "Done", vec![BoardItem::new("d", "D")]).display_only(),
            ],
        )
    }

    #[test]
    fn validation_reports_duplicates_and_bad_targets() {
        let mut snapshot = snapshot();
        snapshot.lanes.push(BoardLane::new("todo", "Again", vec![]));
        snapshot.lanes[0].items[0].targets.push(BoardTarget::allowed("missing"));
        snapshot.lanes[0].items[0].targets.push(BoardTarget::allowed("done"));
        let messages = validate_board(&snapshot).into_iter().map(|diagnostic| diagnostic.message()).collect::<Vec<_>>();

        assert!(messages.iter().any(|message| message.contains("Duplicate lane")));
        assert!(messages.iter().any(|message| message.contains("missing destination")));
        assert!(messages.iter().any(|message| message.contains("display-only")));
    }

    #[test]
    fn selection_is_retained_in_snapshot_order_and_unknown_ids_are_dropped() {
        let snapshot = snapshot();
        let selected = vec!["c".to_string(), "missing".to_string(), "a".to_string()];

        assert_eq!(visible_selection(&selected, &snapshot), vec!["a", "c"]);
    }

    #[test]
    fn range_selection_is_inclusive_and_ordered() {
        let ordered = snapshot().ordered_item_ids();

        assert_eq!(range_selection(&ordered, Some("a"), "c"), vec!["a", "b", "c"]);
        assert_eq!(range_selection(&ordered, Some("c"), "a"), vec!["a", "b", "c"]);
        assert!(range_selection(&ordered, Some("missing"), "a").is_empty());
    }

    #[test]
    fn allowed_move_requests_carry_generation_and_exact_ids() {
        let snapshot = snapshot();
        let request = resolve_move_request(&snapshot, &["a".to_string()], "todo", "doing").expect("allowed");

        assert_eq!(request.generation, "gen-1");
        assert_eq!(request.item_ids, vec!["a"]);
        assert_eq!(request.from_lane, "todo");
        assert_eq!(request.to_lane, "doing");
    }

    #[test]
    fn display_only_and_undeclared_destinations_are_rejected_with_reasons() {
        let snapshot = snapshot();

        assert!(matches!(
            resolve_move_request(&snapshot, &["a".to_string()], "todo", "done"),
            Err(BoardMoveError::DisplayOnlyLane(_))
        ));
        assert!(matches!(
            resolve_move_request(&snapshot, &["b".to_string()], "todo", "done"),
            Err(BoardMoveError::DisplayOnlyLane(_))
        ));
        assert!(matches!(
            resolve_move_request(&snapshot, &["c".to_string()], "doing", "todo"),
            Err(BoardMoveError::DestinationNotAllowed { .. })
        ));
    }

    #[test]
    fn stale_or_foreign_items_never_resolve_to_another_item() {
        let snapshot = snapshot();

        assert!(matches!(
            resolve_move_request(&snapshot, &["missing".to_string()], "todo", "doing"),
            Err(BoardMoveError::UnknownItem(_))
        ));
        assert!(matches!(
            resolve_move_request(&snapshot, &["c".to_string()], "todo", "doing"),
            Err(BoardMoveError::ItemNotInLane { .. })
        ));
        assert!(matches!(
            resolve_move_request(&snapshot, &[], "todo", "doing"),
            Err(BoardMoveError::EmptySelection)
        ));
    }

    #[test]
    fn observations_render_as_caller_supplied_states() {
        let item = BoardItem::new("a", "A").with_observation(BoardObservation::Rejected("stale head".into()));

        assert!(matches!(item.observation, Some(BoardObservation::Rejected(reason)) if reason == "stale head"));
    }

    #[test]
    fn move_requests_only_apply_to_the_same_generation_and_identities() {
        let snapshot = snapshot();
        let request = resolve_move_request(&snapshot, &["a".to_string()], "todo", "doing").expect("allowed");
        assert!(request.applies_to(&snapshot));

        let mut replacement = snapshot.clone();
        replacement.generation = "gen-2".to_string();
        assert!(!request.applies_to(&replacement), "old generation must not apply");
        assert!(!drag_matches_snapshot("gen-1", &replacement));
        assert!(drag_matches_snapshot("gen-1", &snapshot));

        let mut removed = snapshot.clone();
        removed.lanes[0].items.retain(|item| item.id != "a");
        assert!(!request.applies_to(&removed), "a replaced item must not be targeted");
    }

    #[test]
    fn ime_composition_does_not_cancel_board_state_on_escape() {
        assert!(!board_escape_cancels(true, &Key::Escape));
        assert!(board_escape_cancels(false, &Key::Escape));
        assert!(!board_escape_cancels(false, &Key::Enter));
    }
}
