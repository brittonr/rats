use super::*;

const ROOT: &str = "root";
const DIALOG: &str = "dialog";
const ALERT: &str = "alert";
const CONFIRM: &str = "confirm";
const EMPTY_MODAL: &str = "empty-modal";
const SAVE: &str = "save";
const OPEN: &str = "open";
const CANCEL: &str = "cancel";
const ACK: &str = "ack";
const QUIT: &str = "quit";
const DISMISS: &str = "dismiss";
const REPLACEMENT: &str = "replacement";
const HIDDEN: &str = "hidden";
const MISSING_SCOPE: &str = "missing";
const SAVE_LABEL: &str = "Save";
const OPEN_LABEL: &str = "Open";
const CANCEL_LABEL: &str = "Cancel";
const CTRL_S: &str = "Ctrl+S";

fn scope_id(value: &str) -> FocusScopeId {
    FocusScopeId::new(value)
}

fn node_id(value: &str) -> FocusNodeId {
    FocusNodeId::new(value)
}

fn graph() -> FocusGraph {
    FocusGraph::new()
        .with_scope(FocusScope::root(ROOT, "Application"))
        .with_scope(FocusScope::child(DIALOG, ROOT, "Dialog").modal().roving())
        .with_node(
            FocusNode::for_widget(FocusWidgetKind::CommandPalette, SAVE, ROOT, SAVE_LABEL)
                .with_shortcuts(vec![CTRL_S.to_string()]),
        )
        .with_node(FocusNode::new(OPEN, ROOT, FocusRole::Button, OPEN_LABEL).disabled())
        .with_node(FocusNode::new(HIDDEN, ROOT, FocusRole::Button, "Hidden").hidden())
        .with_node(FocusNode::for_widget(
            FocusWidgetKind::Dialog,
            CANCEL,
            DIALOG,
            CANCEL_LABEL,
        ))
}

fn nested_graph() -> FocusGraph {
    graph()
        .with_scope(FocusScope::child(ALERT, DIALOG, "Alert").modal().roving())
        .with_node(FocusNode::new(ACK, ALERT, FocusRole::Button, "Ack"))
}

fn modal_scope_names(graph: &FocusGraph) -> Vec<&str> {
    graph
        .modal_frames()
        .iter()
        .map(|frame| frame.scope.as_str())
        .collect()
}

fn disable_node(graph: &mut FocusGraph, id: &str) {
    if let Some(node) = graph.nodes.get_mut(&node_id(id)) {
        node.disabled = true;
    }
}

fn remove_node(graph: &mut FocusGraph, id: &str) {
    graph.nodes.remove(&node_id(id));
    graph.order.retain(|node| node.as_str() != id);
}

#[test]
fn graph_records_nested_scopes_roles_labels_and_active_focus() {
    let graph = graph().activate_first().unwrap();
    assert_eq!(graph.active_id().map(FocusNodeId::as_str), Some(SAVE));
    assert_eq!(
        graph
            .scope(&scope_id(DIALOG))
            .unwrap()
            .parent
            .as_ref()
            .map(FocusScopeId::as_str),
        Some(ROOT)
    );
    let save = graph.node(&node_id(SAVE)).unwrap();
    assert_eq!(save.role, FocusRole::MenuItem);
    assert_eq!(save.label, SAVE_LABEL);
    assert_eq!(save.shortcuts, vec![CTRL_S.to_string()]);
}

#[test]
fn traversal_skips_disabled_and_hidden_nodes() {
    let graph = graph().activate_first().unwrap();
    let (graph, transition) = graph.move_next().unwrap();
    assert_eq!(
        transition.previous.as_ref().map(FocusNodeId::as_str),
        Some(SAVE)
    );
    assert_eq!(
        transition.active.as_ref().map(FocusNodeId::as_str),
        Some(CANCEL)
    );
    assert_eq!(graph.active_id().map(FocusNodeId::as_str), Some(CANCEL));
}

#[test]
fn modal_trap_keeps_focus_inside_scope_and_restores() {
    let mut graph = graph().activate_first().unwrap();
    let transition = graph.enter_modal(&scope_id(DIALOG)).unwrap();
    assert_eq!(
        transition.active.as_ref().map(FocusNodeId::as_str),
        Some(CANCEL)
    );
    assert_eq!(graph.modal_scope().map(FocusScopeId::as_str), Some(DIALOG));
    assert_eq!(
        graph.clone().focus_node(&node_id(SAVE)).unwrap_err().code,
        FocusErrorCode::ModalEscape
    );
    let transition = graph.leave_modal().unwrap();
    assert_eq!(
        transition.active.as_ref().map(FocusNodeId::as_str),
        Some(SAVE)
    );
    assert_eq!(graph.modal_scope(), None);
    assert!(!transition.fallback);
}

#[test]
fn closing_upper_modal_restores_lower_modal_trap() {
    let mut graph = nested_graph().activate_first().unwrap();
    let lower_transition = graph.enter_modal(&scope_id(DIALOG)).unwrap();
    assert_eq!(
        lower_transition.active.as_ref().map(FocusNodeId::as_str),
        Some(CANCEL),
        "lower modal must activate its first eligible node"
    );

    let upper_transition = graph.enter_modal(&scope_id(ALERT)).unwrap();
    assert_eq!(
        upper_transition.active.as_ref().map(FocusNodeId::as_str),
        Some(ACK)
    );
    assert_eq!(graph.modal_scope().map(FocusScopeId::as_str), Some(ALERT));

    let transition = graph.leave_modal().unwrap();

    assert_eq!(
        transition.active.as_ref().map(FocusNodeId::as_str),
        Some(CANCEL),
        "closing the upper modal must restore lower-modal focus"
    );
    assert_eq!(
        graph.modal_scope().map(FocusScopeId::as_str),
        Some(DIALOG),
        "closing the upper modal must reactivate the lower modal trap"
    );
    assert_eq!(
        graph.focus_node(&node_id(SAVE)).unwrap_err().code,
        FocusErrorCode::ModalEscape,
        "the restored lower trap must still reject base controls"
    );
    assert!(!transition.fallback);
}

#[test]
fn three_level_close_order_restores_each_boundary() {
    let mut graph = nested_graph()
        .with_scope(FocusScope::child(CONFIRM, ALERT, "Confirm").modal())
        .with_node(FocusNode::new(QUIT, CONFIRM, FocusRole::Button, "Quit"))
        .activate_first()
        .unwrap();

    graph.enter_modal(&scope_id(DIALOG)).unwrap();
    graph.enter_modal(&scope_id(ALERT)).unwrap();
    graph.enter_modal(&scope_id(CONFIRM)).unwrap();
    assert_eq!(modal_scope_names(&graph), vec![DIALOG, ALERT, CONFIRM]);

    let transition = graph.leave_modal().unwrap();
    assert_eq!(
        transition.active.as_ref().map(FocusNodeId::as_str),
        Some(ACK)
    );
    assert_eq!(modal_scope_names(&graph), vec![DIALOG, ALERT]);

    let transition = graph.leave_modal().unwrap();
    assert_eq!(
        transition.active.as_ref().map(FocusNodeId::as_str),
        Some(CANCEL)
    );
    assert_eq!(modal_scope_names(&graph), vec![DIALOG]);

    let transition = graph.leave_modal().unwrap();
    assert_eq!(
        transition.active.as_ref().map(FocusNodeId::as_str),
        Some(SAVE)
    );
    assert_eq!(modal_scope_names(&graph), Vec::<&str>::new());
    assert!(graph.modal_scope().is_none());
    assert!(!transition.fallback);
}

#[test]
fn nested_frame_projection_aligns_scope_and_snapshot() {
    let mut graph = nested_graph().activate_first().unwrap();
    graph.enter_modal(&scope_id(DIALOG)).unwrap();
    graph.enter_modal(&scope_id(ALERT)).unwrap();

    let frames = graph.modal_frames();
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[0].scope.as_str(), DIALOG);
    assert_eq!(
        frames[0].saved_focus.as_ref().map(FocusNodeId::as_str),
        Some(SAVE)
    );
    assert_eq!(frames[1].scope.as_str(), ALERT);
    assert_eq!(
        frames[1].saved_focus.as_ref().map(FocusNodeId::as_str),
        Some(CANCEL)
    );
}

#[test]
fn top_modal_reentry_is_idempotent_and_keeps_the_snapshot() {
    let mut graph = nested_graph().activate_first().unwrap();
    graph.enter_modal(&scope_id(DIALOG)).unwrap();

    let transition = graph.enter_modal(&scope_id(DIALOG)).unwrap();
    assert_eq!(
        transition.active.as_ref().map(FocusNodeId::as_str),
        Some(CANCEL)
    );
    assert_eq!(
        graph.modal_frames().len(),
        1,
        "re-entry must not stack a second frame"
    );
    assert_eq!(
        graph.modal_frames()[0]
            .saved_focus
            .as_ref()
            .map(FocusNodeId::as_str),
        Some(SAVE),
        "re-entry must not replace the original snapshot"
    );

    let transition = graph.leave_modal().unwrap();
    assert_eq!(
        transition.active.as_ref().map(FocusNodeId::as_str),
        Some(SAVE),
        "the later close must restore the original snapshot"
    );
}

#[test]
fn duplicate_entry_below_the_top_is_rejected_with_full_preservation() {
    let mut graph = nested_graph().activate_first().unwrap();
    graph.enter_modal(&scope_id(DIALOG)).unwrap();
    graph.enter_modal(&scope_id(ALERT)).unwrap();
    let before = graph.clone();

    let error = graph.enter_modal(&scope_id(DIALOG)).unwrap_err();
    assert_eq!(error.code, FocusErrorCode::DuplicateModalScope);
    assert_eq!(
        error.id.map(|id| id.as_str().to_string()),
        Some(DIALOG.to_string())
    );
    assert_eq!(graph, before, "rejected entry must preserve the full graph");
}

#[test]
fn invalid_upper_modal_entry_preserves_the_lower_trap() {
    let mut graph = nested_graph()
        .with_scope(FocusScope::child(EMPTY_MODAL, ROOT, "Empty").modal())
        .activate_first()
        .unwrap();
    graph.enter_modal(&scope_id(DIALOG)).unwrap();
    let before = graph.clone();

    let missing = graph.enter_modal(&scope_id(MISSING_SCOPE)).unwrap_err();
    assert_eq!(missing.code, FocusErrorCode::UnknownScope);
    assert_eq!(graph, before);

    let non_modal = graph.enter_modal(&scope_id(ROOT)).unwrap_err();
    assert_eq!(non_modal.code, FocusErrorCode::ScopeNotModal);
    assert_eq!(graph, before);

    let empty = graph.enter_modal(&scope_id(EMPTY_MODAL)).unwrap_err();
    assert_eq!(empty.code, FocusErrorCode::NoEligibleTarget);
    assert_eq!(graph, before);
    assert_eq!(
        graph.modal_scope().map(FocusScopeId::as_str),
        Some(DIALOG),
        "the lower trap must stay active after every rejection"
    );
    assert_eq!(
        graph.active_id().map(FocusNodeId::as_str),
        Some(CANCEL),
        "active focus must stay unchanged after every rejection"
    );
}

#[test]
fn close_without_an_open_modal_is_rejected_without_focus_mutation() {
    let mut graph = graph().activate_first().unwrap();
    let before = graph.clone();

    let error = graph.leave_modal().unwrap_err();
    assert_eq!(error.code, FocusErrorCode::NoActiveModal);
    assert_eq!(graph, before);
}

#[test]
fn stale_saved_focus_falls_back_inside_the_base_boundary() {
    // The replacement node is first in traversal order, so a broken base
    // boundary would select it; the accepted rule selects the next eligible
    // base node after the disabled saved target.
    let mut graph = FocusGraph::new()
        .with_scope(FocusScope::root(ROOT, "Application"))
        .with_node(FocusNode::new(
            REPLACEMENT,
            ROOT,
            FocusRole::Button,
            "Replacement",
        ))
        .with_node(FocusNode::new(SAVE, ROOT, FocusRole::Button, SAVE_LABEL))
        .with_scope(FocusScope::child(DIALOG, ROOT, "Dialog").modal())
        .with_node(FocusNode::new(
            CANCEL,
            DIALOG,
            FocusRole::Button,
            CANCEL_LABEL,
        ))
        .activate_first()
        .unwrap();
    assert_eq!(
        graph.active_id().map(FocusNodeId::as_str),
        Some(REPLACEMENT)
    );
    graph.enter_modal(&scope_id(DIALOG)).unwrap();
    assert_eq!(graph.active_id().map(FocusNodeId::as_str), Some(CANCEL));
    disable_node(&mut graph, REPLACEMENT);

    let transition = graph.leave_modal().unwrap();
    assert_eq!(
        transition.active.as_ref().map(FocusNodeId::as_str),
        Some(SAVE),
        "the disabled saved focus must fall back to the next eligible base target"
    );
    assert!(
        transition.fallback,
        "the transition must record the fallback"
    );
    assert_eq!(graph.modal_scope(), None);
}

#[test]
fn stale_saved_focus_falls_back_inside_a_lower_modal_boundary() {
    // ALERT is a sibling modal of DIALOG: its active node stays outside the
    // dialog boundary, so a broken boundary check would restore the base SAVE
    // node instead of the first eligible dialog node.
    let mut graph = FocusGraph::new()
        .with_scope(FocusScope::root(ROOT, "Application"))
        .with_node(FocusNode::new(SAVE, ROOT, FocusRole::Button, SAVE_LABEL))
        .with_scope(FocusScope::child(DIALOG, ROOT, "Dialog").modal())
        .with_node(FocusNode::new(
            CANCEL,
            DIALOG,
            FocusRole::Button,
            CANCEL_LABEL,
        ))
        .with_node(FocusNode::new(
            DISMISS,
            DIALOG,
            FocusRole::Button,
            "Dismiss",
        ))
        .with_scope(FocusScope::child(ALERT, ROOT, "Alert").modal())
        .with_node(FocusNode::new(ACK, ALERT, FocusRole::Button, "Ack"))
        .activate_first()
        .unwrap();
    graph.enter_modal(&scope_id(DIALOG)).unwrap();
    graph.enter_modal(&scope_id(ALERT)).unwrap();
    assert_eq!(graph.active_id().map(FocusNodeId::as_str), Some(ACK));
    remove_node(&mut graph, CANCEL);

    let transition = graph.leave_modal().unwrap();
    assert_eq!(
        transition.active.as_ref().map(FocusNodeId::as_str),
        Some(DISMISS),
        "the fallback must select the first eligible target inside the lower modal boundary"
    );
    assert!(transition.fallback);
    assert_eq!(graph.modal_scope().map(FocusScopeId::as_str), Some(DIALOG));
}

#[test]
fn modal_close_without_any_target_rejects_without_partial_mutation() {
    // A sibling modal over the lower dialog: its nodes are outside the dialog
    // boundary, so disabling the dialog nodes leaves no restore or fallback
    // target for the close.
    let mut graph = graph()
        .with_scope(FocusScope::child("other", ROOT, "Other").modal())
        .with_node(FocusNode::new(
            "other-btn",
            "other",
            FocusRole::Button,
            "Other",
        ))
        .activate_first()
        .unwrap();
    graph.enter_modal(&scope_id(DIALOG)).unwrap();
    graph.enter_modal(&scope_id("other")).unwrap();
    disable_node(&mut graph, CANCEL);
    let before = graph.clone();

    let error = graph.leave_modal().unwrap_err();
    assert_eq!(error.code, FocusErrorCode::NoEligibleTarget);
    assert_eq!(graph, before, "rejected close must restore the modal frame");
    assert_eq!(
        graph.modal_scope().map(FocusScopeId::as_str),
        Some("other"),
        "the rejected close must leave the top frame exactly as it was"
    );
}

#[test]
fn non_modal_frame_state_is_rejected_by_validation() {
    let mut graph = graph().activate_first().unwrap();
    graph.enter_modal(&scope_id(DIALOG)).unwrap();
    // Corrupt the accepted state: reclassify the open modal scope as non-modal.
    if let Some(scope) = graph.scopes.get_mut(&scope_id(DIALOG)) {
        scope.modal = false;
    }
    assert_eq!(
        graph.validate().unwrap_err().code,
        FocusErrorCode::ScopeNotModal
    );
}

#[test]
fn renderer_adapters_project_shared_semantics() {
    let graph = graph().activate_first().unwrap();
    let aria = graph.aria_projection().unwrap();
    assert_eq!(aria.active_id, SAVE);
    assert_eq!(aria.role, FocusRole::MenuItem.label());
    assert_eq!(aria.label, SAVE_LABEL);
    assert_eq!(aria.live_region, "Menu item: Save");
    let tui = graph.tui_projection().unwrap();
    assert_eq!(tui.active_id, SAVE);
    assert_eq!(tui.status_text, "Menu item: Save");
    assert_eq!(tui.style_state, STYLE_FOCUSED);
    assert_eq!(tui.shortcuts, vec![CTRL_S.to_string()]);
}

#[test]
fn missing_label_is_rejected() {
    let graph = FocusGraph::new()
        .with_scope(FocusScope::root(ROOT, "Application"))
        .with_node(FocusNode::new(SAVE, ROOT, FocusRole::Button, ""));
    assert_eq!(
        graph.validate().unwrap_err().code,
        FocusErrorCode::MissingLabel
    );
}

#[test]
fn unknown_scope_is_rejected() {
    let graph = FocusGraph::new()
        .with_scope(FocusScope::root(ROOT, "Application"))
        .with_node(FocusNode::new(
            SAVE,
            MISSING_SCOPE,
            FocusRole::Button,
            SAVE_LABEL,
        ));
    assert_eq!(
        graph.validate().unwrap_err().code,
        FocusErrorCode::UnknownScope
    );
}

#[test]
fn disabled_active_node_is_rejected() {
    let mut graph = FocusGraph::new()
        .with_scope(FocusScope::root(ROOT, "Application"))
        .with_node(FocusNode::new(SAVE, ROOT, FocusRole::Button, SAVE_LABEL).disabled());
    graph.active = Some(node_id(SAVE));
    assert_eq!(
        graph.validate().unwrap_err().code,
        FocusErrorCode::ActiveDisabled
    );
}

#[test]
fn hidden_active_node_is_rejected() {
    let mut graph = FocusGraph::new()
        .with_scope(FocusScope::root(ROOT, "Application"))
        .with_node(FocusNode::new(SAVE, ROOT, FocusRole::Button, SAVE_LABEL).hidden());
    graph.active = Some(node_id(SAVE));
    assert_eq!(
        graph.validate().unwrap_err().code,
        FocusErrorCode::ActiveHidden
    );
}

#[test]
fn no_eligible_target_is_rejected() {
    let graph = FocusGraph::new()
        .with_scope(FocusScope::root(ROOT, "Application"))
        .with_node(FocusNode::new(OPEN, ROOT, FocusRole::Button, OPEN_LABEL).disabled());
    assert_eq!(
        graph.activate_first().unwrap_err().code,
        FocusErrorCode::NoEligibleTarget
    );
}
