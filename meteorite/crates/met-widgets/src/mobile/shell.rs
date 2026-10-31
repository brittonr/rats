//! Dioxus shells for Meteorite mobile primitive projections.

use dioxus::prelude::*;

use super::base::*;

const ROOT_CLASS: &str = "met-mobile";
const ITEM_CLASS: &str = "met-mobile-item";
const ACTIVE_CLASS: &str = "met-mobile-active";
const DISABLED_CLASS: &str = "met-mobile-disabled";
const HIDDEN_CLASS: &str = "met-mobile-hidden";
const DIAGNOSTIC_CLASS: &str = "met-mobile-diagnostic";
const BADGE_CLASS: &str = "met-mobile-badge";
const EMPTY_CLASS: &str = "";

#[derive(Props, Clone, PartialEq)]
pub struct PrimitiveProps {
    pub projection: Projection,
    #[props(default)]
    pub on_intent: Option<EventHandler<Intent>>,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn ActionSheet(props: PrimitiveProps) -> Element {
    primitive_view(props)
}

#[component]
pub fn AppBar(props: PrimitiveProps) -> Element {
    primitive_view(props)
}

#[component]
pub fn BottomNavigation(props: PrimitiveProps) -> Element {
    primitive_view(props)
}

#[component]
pub fn BottomSheet(props: PrimitiveProps) -> Element {
    primitive_view(props)
}

#[component]
pub fn FloatingActionButton(props: PrimitiveProps) -> Element {
    primitive_view(props)
}

#[component]
pub fn PullToRefresh(props: PrimitiveProps) -> Element {
    primitive_view(props)
}

#[component]
pub fn SafeArea(props: PrimitiveProps) -> Element {
    primitive_view(props)
}

#[component]
pub fn KeyboardAvoidingView(props: PrimitiveProps) -> Element {
    primitive_view(props)
}

#[component]
pub fn SearchBar(props: PrimitiveProps) -> Element {
    primitive_view(props)
}

#[component]
pub fn SegmentedControl(props: PrimitiveProps) -> Element {
    primitive_view(props)
}

#[component]
pub fn FilterChips(props: PrimitiveProps) -> Element {
    primitive_view(props)
}

#[component]
pub fn SwipeableListItem(props: PrimitiveProps) -> Element {
    primitive_view(props)
}

fn primitive_view(props: PrimitiveProps) -> Element {
    let root_class = projection_classes(&props.projection, &props.class);
    let kind = primitive_kind_name(props.projection.kind);
    let state = props.projection.state_label.clone();
    let items = props.projection.items.clone();
    let diagnostics = props.projection.diagnostics.clone();
    let intents = props.projection.intents.clone();
    let bounds = props.projection.bounds;

    rsx! {
        section {
            class: "{root_class}",
            "data-testid": props.testid.unwrap_or_default(),
            "data-kind": "{kind}",
            "data-state": "{state}",
            "data-x-px": "{bounds.x_px}",
            "data-y-px": "{bounds.y_px}",
            "data-width-px": "{bounds.width_px}",
            "data-height-px": "{bounds.height_px}",
            for item in items {
                PrimitiveItem { item: item, intents: intents.clone(), on_intent: props.on_intent.clone() }
            }
            for diagnostic in diagnostics {
                div {
                    class: DIAGNOSTIC_CLASS,
                    "data-code": "{diagnostic.code:?}",
                    "data-item-id": diagnostic.item_id.unwrap_or_default(),
                    "{diagnostic.message}"
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct PrimitiveItemProps {
    item: ItemProjection,
    intents: Vec<Intent>,
    #[props(default)]
    on_intent: Option<EventHandler<Intent>>,
}

#[component]
fn PrimitiveItem(props: PrimitiveItemProps) -> Element {
    let class = item_classes(&props.item);
    let label = props.item.label.clone();
    let item_id = props.item.id.clone();
    let disabled = props.item.disabled || props.item.hidden;
    let intent = intent_for_item(&props.intents, &props.item);
    let handler = props.on_intent.clone();

    rsx! {
        button {
            class: "{class}",
            disabled,
            "data-item-id": "{item_id}",
            onclick: move |_| emit_intent(&handler, &intent, disabled),
            "{label}"
            if let Some(badge) = props.item.badge {
                span { class: BADGE_CLASS, "{badge}" }
            }
        }
    }
}

#[must_use]
pub fn projection_classes(projection: &Projection, extra_class: &str) -> String {
    debug_assert!(!projection.state_label.is_empty());
    debug_assert!(projection.progress_per_mille <= progress_ceiling_per_mille());
    join_classes(&[
        ROOT_CLASS,
        primitive_kind_class(projection.kind),
        if projection.diagnostics.is_empty() {
            EMPTY_CLASS
        } else {
            DIAGNOSTIC_CLASS
        },
        extra_class,
    ])
}

#[must_use]
pub fn item_classes(item: &ItemProjection) -> String {
    debug_assert!(!item.id.is_empty());
    debug_assert!(!item.label.is_empty());
    join_classes(&[
        ITEM_CLASS,
        role_class(item.role),
        if item.active { ACTIVE_CLASS } else { EMPTY_CLASS },
        if item.disabled { DISABLED_CLASS } else { EMPTY_CLASS },
        if item.hidden { HIDDEN_CLASS } else { EMPTY_CLASS },
    ])
}

fn emit_intent(handler: &Option<EventHandler<Intent>>, intent: &Option<Intent>, disabled: bool) {
    if disabled {
        return;
    }
    if let (Some(handler), Some(intent)) = (handler, intent) {
        handler.call(intent.clone());
    }
}

/// The projection intent a click on `item` emits, if the projection offers one.
pub(super) fn intent_for_item(intents: &[Intent], item: &ItemProjection) -> Option<Intent> {
    intents.iter().find(|intent| intent_targets_item(intent, item)).cloned()
}

fn intent_targets_item(intent: &Intent, item: &ItemProjection) -> bool {
    match intent {
        Intent::Activate(id) | Intent::Navigate(id) | Intent::Select(id) | Intent::Toggle(id) | Intent::Commit(id) => {
            *id == item.id
        }
        // `Cancel` carries no identifier: it belongs to the item whose role is Cancel.
        Intent::Cancel => item.role == ActionRole::Cancel,
        Intent::Dismiss | Intent::Refresh | Intent::Submit(_) | Intent::DragTo(_) => false,
    }
}

fn primitive_kind_class(kind: PrimitiveKind) -> &'static str {
    match kind {
        PrimitiveKind::ActionSheet => "met-mobile-action-sheet",
        PrimitiveKind::AppBar => "met-mobile-app-bar",
        PrimitiveKind::BottomNavigation => "met-mobile-bottom-navigation",
        PrimitiveKind::BottomSheet => "met-mobile-bottom-sheet",
        PrimitiveKind::FloatingActionButton => "met-mobile-fab",
        PrimitiveKind::PullToRefresh => "met-mobile-pull-refresh",
        PrimitiveKind::SafeArea => "met-mobile-safe-area",
        PrimitiveKind::KeyboardAvoidingView => "met-mobile-keyboard-avoiding",
        PrimitiveKind::SearchBar => "met-mobile-search-bar",
        PrimitiveKind::SegmentedControl => "met-mobile-segmented-control",
        PrimitiveKind::FilterChips => "met-mobile-filter-chips",
        PrimitiveKind::SwipeableListItem => "met-mobile-swipeable-list-item",
    }
}

fn primitive_kind_name(kind: PrimitiveKind) -> &'static str {
    match kind {
        PrimitiveKind::ActionSheet => "action-sheet",
        PrimitiveKind::AppBar => "app-bar",
        PrimitiveKind::BottomNavigation => "bottom-navigation",
        PrimitiveKind::BottomSheet => "bottom-sheet",
        PrimitiveKind::FloatingActionButton => "floating-action-button",
        PrimitiveKind::PullToRefresh => "pull-to-refresh",
        PrimitiveKind::SafeArea => "safe-area",
        PrimitiveKind::KeyboardAvoidingView => "keyboard-avoiding-view",
        PrimitiveKind::SearchBar => "search-bar",
        PrimitiveKind::SegmentedControl => "segmented-control",
        PrimitiveKind::FilterChips => "filter-chips",
        PrimitiveKind::SwipeableListItem => "swipeable-list-item",
    }
}

fn role_class(role: ActionRole) -> &'static str {
    match role {
        ActionRole::Normal => "met-mobile-normal",
        ActionRole::Destructive => "met-mobile-destructive",
        ActionRole::Cancel => "met-mobile-cancel",
        ActionRole::Navigation => "met-mobile-navigation",
        ActionRole::Primary => "met-mobile-primary",
        ActionRole::Secondary => "met-mobile-secondary",
    }
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

fn progress_ceiling_per_mille() -> u32 {
    1_000
}
