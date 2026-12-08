//! Closed mounted-browser fixture for the production board view.
//!
//! Selection, range anchors and accepted lane membership stay caller-owned.
//! Drag, inline destination choices and keyboard Move emit the same typed
//! request; the fixture applies membership only through an explicit accept
//! control and rejects requests whose generation no longer matches.

use dioxus::prelude::*;
use met_widgets::BoardIntent;
use met_widgets::BoardItem;
use met_widgets::BoardLane;
use met_widgets::BoardMoveRequest;
use met_widgets::BoardObservation;
use met_widgets::BoardSelectionMode;
use met_widgets::BoardSnapshot;
use met_widgets::BoardTarget;
use met_widgets::BoardView;
use met_widgets::visible_selection;

const FIXTURE_ID: &str = "mounted-board.meteorite.v1";
const LONG_TITLE: &str =
    "A deliberately long board card title that must wrap without hiding its controls or collapsing the lane";
const BOARD_FIXTURE_CSS: &str = r#"
.mounted-board-fixture, .mounted-board-fixture * { box-sizing: border-box; }
.mounted-board-fixture { display: flex; flex-direction: column; gap: 12px; max-width: 100%; }
.mounted-board-instance { border: 1px solid #9aa4b2; padding: 12px; max-width: 100%; overflow-wrap: anywhere; }
.mounted-board-controls { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 12px; }
.mounted-board-narrow { max-width: 360px; overflow-x: auto; }
.met-board { max-width: 100%; }
.met-board-lanes { display: flex; flex-wrap: wrap; gap: 8px; }
.met-board-lane { border: 1px solid #6b7280; padding: 8px; min-width: 180px; max-width: 100%; }
.met-board-lane--display-only { background: #f3f4f6; }
.met-board-card { border: 1px solid #9aa4b2; padding: 8px; margin-bottom: 6px; overflow-wrap: anywhere; background: #ffffff; }
.met-board-card--selected { outline: 3px solid #2563eb; outline-offset: 2px; }
.met-board-card--dragging { opacity: 0.55; border-style: dashed; }
.met-board-card--pending { border-color: #b45309; }
.met-board-card--unknown { border-color: #7c3aed; }
.met-board-card--rejected { border-color: #b91c1c; }
.met-board-card-header { display: flex; align-items: flex-start; gap: 6px; }
.met-board-card-title { text-align: left; overflow-wrap: anywhere; }
.met-board-move-targets { display: flex; flex-direction: column; gap: 4px; margin-top: 6px; }
.met-board-disabled-reason { color: #7f1d1d; }
.met-board-notice { color: #7f1d1d; }
.mounted-board-list { border-collapse: collapse; width: 100%; margin-top: 8px; }
.mounted-board-list th, .mounted-board-list td { border: 1px solid #9aa4b2; padding: 4px 6px; text-align: left; overflow-wrap: anywhere; }
.mounted-board-outside-input { margin-top: 8px; }
@media (max-width: 640px) { .mounted-board-instance { width: 100%; } .met-board-lane { min-width: 140px; } }
"#;

/// Mounts the production board over caller-owned snapshots and selection.
#[component]
pub fn BrowserMountedBoardFixture() -> Element {
    let mut snapshot = use_signal(base_snapshot);
    let mut selected = use_signal(|| vec![String::from("a")]);
    let mut anchor = use_signal(|| None::<String>);
    let mut show_board = use_signal(|| true);
    let mut narrow = use_signal(|| false);
    let mut intents = use_signal(|| 0_usize);
    let mut last_intent = use_signal(|| String::from("none"));
    let mut select_count = use_signal(|| 0_usize);
    let mut range_count = use_signal(|| 0_usize);
    let mut clear_count = use_signal(|| 0_usize);
    let mut request_count = use_signal(|| 0_usize);
    let mut activate_count = use_signal(|| 0_usize);
    let mut applied_count = use_signal(|| 0_usize);
    let mut last_request = use_signal(|| None::<BoardMoveRequest>);
    let snapshot_value = snapshot();
    let raw_selected = selected();
    let visible = visible_selection(&raw_selected, &snapshot_value);
    let removed = raw_selected.iter().any(|id| !visible.contains(id));
    let request_text = last_request().as_ref().map(request_summary).unwrap_or_default();
    let request_applicable = last_request().as_ref().is_some_and(|request| request.applies_to(&snapshot_value));
    let ordered = snapshot_value.ordered_item_ids();
    let list_rows = ordered
        .iter()
        .filter_map(|id| {
            snapshot_value
                .item(id)
                .map(|(lane, item)| (id.clone(), item.title.clone(), lane.title.clone(), raw_selected.contains(id)))
        })
        .collect::<Vec<_>>();
    let board_class = if narrow() {
        "mounted-board-instance mounted-board-narrow"
    } else {
        "mounted-board-instance"
    };

    rsx! {
        style { "{BOARD_FIXTURE_CSS}" }
        section {
            id: "mounted-board-fixture",
            class: "mounted-board-fixture",
            "data-mounted-board": FIXTURE_ID,
            "data-board-ready": "true",
            div {
                class: "{board_class}",
                "data-board-instance": "primary",
                "data-board-ready": "true",
                "data-board-generation": snapshot_value.generation.clone(),
                "data-board-selected": raw_selected.join(","),
                "data-board-visible-selected": visible.join(","),
                "data-board-retained-count": raw_selected.len(),
                "data-board-visible-count": visible.len(),
                "data-board-selection-removed": if removed { "true" } else { "false" },
                "data-board-intents": intents(),
                "data-board-last-intent": last_intent(),
                "data-board-select-count": select_count(),
                "data-board-range-count": range_count(),
                "data-board-clear-count": clear_count(),
                "data-board-request-count": request_count(),
                "data-board-activate-count": activate_count(),
                "data-board-applied-count": applied_count(),
                "data-board-last-request": request_text.clone(),
                "data-board-last-request-applicable": if request_applicable { "true" } else { "false" },
                "data-board-board-mounted": if show_board() { "true" } else { "false" },
                "data-board-authorized-effects": "0",
                div { class: "mounted-board-controls",
                    button { id: "board-snapshot-base", r#type: "button", onclick: move |_| snapshot.set(base_snapshot()), "Base snapshot" }
                    button { id: "board-snapshot-reordered", r#type: "button", onclick: move |_| snapshot.set(reordered_snapshot()), "Equivalent reordered snapshot" }
                    button { id: "board-snapshot-filtered", r#type: "button", onclick: move |_| snapshot.set(filtered_snapshot()), "Filtered snapshot" }
                    button { id: "board-snapshot-removed", r#type: "button", onclick: move |_| snapshot.set(removed_snapshot()), "Snapshot with selected item removed" }
                    button { id: "board-snapshot-empty", r#type: "button", onclick: move |_| snapshot.set(BoardSnapshot::new("gen-empty", vec![])), "Empty snapshot" }
                    button { id: "board-snapshot-observations", r#type: "button", onclick: move |_| snapshot.set(observations_snapshot()), "Pending and unknown observations" }
                    button { id: "board-snapshot-replaced", r#type: "button", onclick: move |_| snapshot.set(replaced_snapshot()), "Replaced identity snapshot" }
                    button { id: "board-accept-move", r#type: "button", onclick: move |_| {
                        if let Some(request) = last_request() && request.applies_to(&snapshot()) {
                            let mut next = snapshot();
                            let moving = {
                                let Some(lane) = next.lanes.iter_mut().find(|lane| lane.id == request.from_lane) else { return };
                                let (moving, kept) = std::mem::take(&mut lane.items).into_iter().partition(|item| request.item_ids.contains(&item.id));
                                lane.items = kept;
                                moving
                            };
                            let Some(destination) = next.lanes.iter_mut().find(|lane| lane.id == request.to_lane) else { return };
                            destination.items.extend(moving);
                            next.generation = format!("{}-applied", request.generation);
                            snapshot.set(next);
                            applied_count += 1;
                        }
                    }, "Accept last move request" }
                    button { id: "board-unmount", r#type: "button", onclick: move |_| show_board.set(false), "Unmount board" }
                    button { id: "board-remount", r#type: "button", onclick: move |_| show_board.set(true), "Remount board" }
                    button { id: "board-narrow", r#type: "button", onclick: move |_| narrow.set(!narrow()), "Toggle narrow" }
                }
                a { id: "board-host-link", href: "#host-link", "Host link outside the board" }
                input {
                    class: "mounted-board-outside-input",
                    "aria-label": "Unrelated board host text input",
                    placeholder: "host input"
                }
                if show_board() {
                    div {
                        id: "mounted-board-production",
                        BoardView {
                            snapshot: snapshot_value.clone(),
                            selected_ids: visible.clone(),
                            range_anchor: anchor(),
                            label: "Mounted board",
                            on_intent: move |intent| {
                                intents += 1;
                                match intent {
                                    BoardIntent::Select { item_id, mode, .. } => {
                                        select_count += 1;
                                        last_intent.set(format!("select:{item_id}:{mode:?}"));
                                        match mode {
                                            BoardSelectionMode::Toggle => {
                                                let mut ids = selected();
                                                if let Some(position) = ids.iter().position(|id| id == &item_id) {
                                                    ids.remove(position);
                                                } else {
                                                    ids.push(item_id.clone());
                                                }
                                                selected.set(ids);
                                                if anchor().is_none() {
                                                    anchor.set(Some(item_id));
                                                }
                                            }
                                            BoardSelectionMode::Replace => {
                                                selected.set(vec![item_id.clone()]);
                                                anchor.set(Some(item_id));
                                            }
                                            BoardSelectionMode::Range => {
                                                selected.set(vec![item_id.clone()]);
                                                anchor.set(Some(item_id));
                                            }
                                        }
                                    }
                                    BoardIntent::SelectRange { item_ids, .. } => {
                                        range_count += 1;
                                        last_intent.set(format!("range:{}", item_ids.join(",")));
                                        selected.set(item_ids);
                                    }
                                    BoardIntent::ClearSelection { .. } => {
                                        clear_count += 1;
                                        last_intent.set(String::from("clear"));
                                        selected.set(Vec::new());
                                        anchor.set(None);
                                    }
                                    BoardIntent::RequestMove { request, .. } => {
                                        request_count += 1;
                                        last_intent.set(format!("request:{}", request_summary(&request)));
                                        last_request.set(Some(request));
                                    }
                                    BoardIntent::Activate { item_id, .. } => {
                                        activate_count += 1;
                                        last_intent.set(format!("activate:{item_id}"));
                                    }
                                }
                            },
                        }
                    }
                }
                table { id: "mounted-board-list", class: "mounted-board-list", "aria-label": "Board selection list",
                    thead { tr { th { scope: "col", "Item" } th { scope: "col", "Lane" } th { scope: "col", "Selected" } } }
                    tbody {
                        for (id, title, lane_title, checked) in list_rows.iter() {
                            tr { key: "{id}", "data-list-item-id": "{id}",
                                td { "{title}" }
                                td { "{lane_title}" }
                                td {
                                    input {
                                        r#type: "checkbox",
                                        checked: *checked,
                                        "aria-label": "Select {title} in the list",
                                        onchange: {
                                            let id = id.clone();
                                            move |_| {
                                                let mut ids = selected();
                                                if let Some(position) = ids.iter().position(|candidate| candidate == &id) {
                                                    ids.remove(position);
                                                } else {
                                                    ids.push(id.clone());
                                                }
                                                selected.set(ids);
                                            }
                                        },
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

fn request_summary(request: &BoardMoveRequest) -> String {
    format!("{}|{}|{}|{}", request.generation, request.item_ids.join(","), request.from_lane, request.to_lane)
}

fn item_targets() -> Vec<BoardTarget> {
    vec![
        BoardTarget::allowed("doing"),
        BoardTarget::disabled("done", "requires review"),
    ]
}

fn base_snapshot() -> BoardSnapshot {
    BoardSnapshot::new(
        "gen-1",
        vec![
            BoardLane::new(
                "todo",
                "Todo",
                vec![
                    BoardItem::new("a", "Alpha item").with_detail("First card").with_targets(item_targets()),
                    BoardItem::new("b", "Beta item").with_targets(vec![BoardTarget::allowed("doing")]),
                    BoardItem::new("long", LONG_TITLE).with_targets(vec![BoardTarget::allowed("doing")]),
                ],
            ),
            BoardLane::new(
                "doing",
                "Doing",
                vec![BoardItem::new("c", "Gamma item").with_observation(BoardObservation::Pending)],
            ),
            BoardLane::new(
                "done",
                "Done",
                vec![
                    BoardItem::new("d", "Done item")
                        .with_observation(BoardObservation::Unknown("provider pending".into())),
                ],
            )
            .display_only(),
        ],
    )
}

fn reordered_snapshot() -> BoardSnapshot {
    let mut snapshot = base_snapshot();
    snapshot.generation = String::from("gen-reordered");
    if let Some(lane) = snapshot.lanes.iter_mut().find(|lane| lane.id == "todo") {
        lane.items.reverse();
    }
    snapshot
}

fn filtered_snapshot() -> BoardSnapshot {
    let mut snapshot = base_snapshot();
    snapshot.generation = String::from("gen-filtered");
    if let Some(lane) = snapshot.lanes.iter_mut().find(|lane| lane.id == "todo") {
        lane.items.retain(|item| item.id != "a");
    }
    snapshot
}

fn removed_snapshot() -> BoardSnapshot {
    let mut snapshot = base_snapshot();
    snapshot.generation = String::from("gen-removed");
    for lane in &mut snapshot.lanes {
        lane.items.retain(|item| item.id != "a");
    }
    snapshot
}

fn observations_snapshot() -> BoardSnapshot {
    BoardSnapshot::new(
        "gen-observations",
        vec![BoardLane::new(
            "todo",
            "Todo",
            vec![
                BoardItem::new("a", "Alpha item")
                    .with_observation(BoardObservation::Pending)
                    .with_targets(vec![BoardTarget::allowed("doing")]),
                BoardItem::new("b", "Beta item").with_observation(BoardObservation::Unknown("transport lost".into())),
            ],
        )],
    )
}

fn replaced_snapshot() -> BoardSnapshot {
    BoardSnapshot::new(
        "gen-2",
        vec![
            BoardLane::new(
                "todo",
                "Todo",
                vec![
                    BoardItem::new("a2", "Replacement at Alpha position")
                        .with_targets(vec![BoardTarget::allowed("doing")]),
                    BoardItem::new("b", "Beta item").with_targets(vec![BoardTarget::allowed("doing")]),
                ],
            ),
            BoardLane::new("doing", "Doing", vec![BoardItem::new("c", "Gamma item")]),
            BoardLane::new("done", "Done", vec![]).display_only(),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use met_widgets::resolve_move_request;

    #[test]
    fn fixture_snapshots_share_identities_with_explicit_membership() {
        let base = base_snapshot();
        let reordered = reordered_snapshot();
        assert_eq!(base.ordered_item_ids(), vec!["a", "b", "long", "c", "d"]);
        assert_eq!(reordered.ordered_item_ids(), vec!["long", "b", "a", "c", "d"]);
        assert_eq!(visible_selection(&[String::from("a")], &reordered), vec!["a"]);
        assert!(visible_selection(&[String::from("a")], &filtered_snapshot()).is_empty());

        let request = resolve_move_request(&base, &["a".to_string()], "todo", "doing").expect("allowed");
        assert!(request.applies_to(&base));
        assert!(!request.applies_to(&replaced_snapshot()));
    }

    #[test]
    fn drag_drop_and_the_destination_chooser_share_one_request_resolver() {
        let snapshot = base_snapshot();
        let item_ids = vec![String::from("a")];
        let chooser = resolve_move_request(&snapshot, &item_ids, "todo", "doing").expect("chooser target");
        let drop = resolve_move_request(&snapshot, &item_ids, "todo", "doing").expect("drop target");

        assert_eq!(request_summary(&chooser), request_summary(&drop));
        assert_eq!(chooser.generation, snapshot.generation);
        assert_eq!(chooser.to_lane, "doing");
        assert!(chooser.applies_to(&snapshot));
        assert!(!chooser.applies_to(&replaced_snapshot()), "an old drag cannot apply to a replacement snapshot");
        assert!(
            replaced_snapshot().item("a").is_none(),
            "the replacement snapshot does not reuse the dragged identity"
        );
    }
}
