use dioxus::prelude::*;

pub mod accessibility;
pub mod semantics {
    pub use super::accessibility::*;
}

const ROOT_CLASS: &str = "met-chrome";
const ITEM_CLASS: &str = "met-chrome-item";
const CONTROL_CLASS: &str = "met-chrome-control";
const LABEL_CLASS: &str = "met-chrome-label";
const SEPARATOR_CLASS: &str = "met-chrome-separator";
const ACTIVE_CLASS: &str = "met-chrome-active";
const DISABLED_CLASS: &str = "met-chrome-disabled";
const TRUNCATED_CLASS: &str = "met-chrome-truncated";
const DIAGNOSTIC_CLASS: &str = "met-chrome-diagnostic";
const CONTENT_CLASS: &str = "met-chrome-content";
const TITLE_CLASS: &str = "met-chrome-title";
const EMPTY_ATTR: &str = "";

#[derive(Props, Clone, PartialEq)]
pub struct SurfaceProps {
    pub model: ratcore::chrome_primitives::MeteoriteChromeModel,
    #[props(default)]
    pub on_intent: Option<EventHandler<String>>,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    pub children: Element,
}

#[component]
pub fn Surface(props: SurfaceProps) -> Element {
    let component = ratcore::chrome_primitives::project_meteorite_chrome_component(&props.model);
    let root_class = surface_classes(&component.chrome, &props.class);
    let items = component.chrome.items.clone();
    let diagnostics = component.chrome.diagnostics.clone();
    let title = component.chrome.title.clone();
    let content_slot_id = component.chrome.content_slot_id.clone();
    let surface_id = component.chrome.surface_id.clone();

    rsx! {
        section {
            class: "{root_class}",
            "data-testid": props.testid.unwrap_or_default(),
            "data-surface-id": "{surface_id}",
            header { class: TITLE_CLASS, "{title}" }
            nav { class: "met-chrome-items",
                for item in items {
                    ItemView { item: item, on_intent: props.on_intent.clone() }
                }
            }
            div {
                class: CONTENT_CLASS,
                "data-content-slot": "{content_slot_id}",
                {props.children}
            }
            for diagnostic in diagnostics {
                DiagnosticView { diagnostic: diagnostic }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct KindProps {
    pub model: ratcore::chrome_primitives::MeteoriteChromeModel,
    #[props(default)]
    pub on_intent: Option<EventHandler<String>>,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    pub children: Element,
}

#[component]
pub fn TitleBar(props: KindProps) -> Element {
    render_kind_surface(props)
}

#[component]
pub fn MenuBar(props: KindProps) -> Element {
    render_kind_surface(props)
}

#[component]
pub fn Toolbar(props: KindProps) -> Element {
    render_kind_surface(props)
}

#[component]
pub fn StatusBar(props: KindProps) -> Element {
    render_kind_surface(props)
}

#[component]
pub fn Breadcrumbs(props: KindProps) -> Element {
    render_kind_surface(props)
}

#[component]
pub fn OverlayFrame(props: KindProps) -> Element {
    render_kind_surface(props)
}

#[component]
pub fn DialogFrame(props: KindProps) -> Element {
    render_kind_surface(props)
}

fn render_kind_surface(props: KindProps) -> Element {
    rsx! {
        Surface {
            model: props.model,
            on_intent: props.on_intent,
            class: props.class,
            testid: props.testid,
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct ItemViewProps {
    item: ratcore::chrome_primitives::ChromeItemProjection,
    #[props(default)]
    on_intent: Option<EventHandler<String>>,
}

#[component]
fn ItemView(props: ItemViewProps) -> Element {
    let class = item_classes(&props.item);
    let action_id = props.item.action_id.clone();
    let is_enabled = props.item.enabled;
    let handler = props.on_intent.clone();

    match props.item.kind {
        ratcore::chrome_primitives::ChromeItemKind::Separator => rsx! {
            span { class: "{class}", role: "separator", "data-item-id": "{props.item.id}" }
        },
        ratcore::chrome_primitives::ChromeItemKind::Label => rsx! {
            span { class: "{class}", "data-item-id": "{props.item.id}", "{props.item.label}" }
        },
        ratcore::chrome_primitives::ChromeItemKind::Control => rsx! {
            button {
                class: "{class}",
                disabled: !is_enabled,
                "data-item-id": "{props.item.id}",
                "data-action-id": action_id
                    .as_ref()
                    .map_or_else(String::new, ToString::to_string),
                onclick: move |_| emit_action(&handler, &action_id, is_enabled),
                "{props.item.label}"
            }
        },
    }
}

#[derive(Props, Clone, PartialEq)]
struct DiagnosticViewProps {
    diagnostic: ratcore::chrome_primitives::ChromeDiagnostic,
}

#[component]
fn DiagnosticView(props: DiagnosticViewProps) -> Element {
    let item_id = props.diagnostic.item_id.clone().unwrap_or_default();

    rsx! {
        div {
            class: DIAGNOSTIC_CLASS,
            "data-diagnostic-code": "{props.diagnostic.code:?}",
            "data-diagnostic-item": "{item_id}",
            "{props.diagnostic.message}"
        }
    }
}

#[must_use]
pub fn surface_classes(
    projection: &ratcore::chrome_primitives::MeteoriteChromeProjection,
    extra_class: &str,
) -> String {
    debug_assert!(!projection.surface_id.is_empty());
    debug_assert!(!projection.content_slot_id.is_empty());

    join_classes(&[
        ROOT_CLASS,
        surface_kind_class(projection.kind),
        if projection.diagnostics.is_empty() {
            EMPTY_ATTR
        } else {
            DIAGNOSTIC_CLASS
        },
        extra_class,
    ])
}

#[must_use]
pub fn item_classes(item: &ratcore::chrome_primitives::ChromeItemProjection) -> String {
    debug_assert!(!item.id.is_empty());
    debug_assert!(item.kind != ratcore::chrome_primitives::ChromeItemKind::Control || item.action_id.is_some());

    join_classes(&[
        ITEM_CLASS,
        item_kind_class(item.kind),
        if item.active { ACTIVE_CLASS } else { EMPTY_ATTR },
        if item.enabled { EMPTY_ATTR } else { DISABLED_CLASS },
        if item.truncated { TRUNCATED_CLASS } else { EMPTY_ATTR },
    ])
}

#[must_use]
pub fn emitted_intents(model: &ratcore::chrome_primitives::MeteoriteChromeModel) -> Vec<String> {
    let projection = ratcore::chrome_primitives::project_meteorite_chrome_component(model);
    projection.emitted_intents.into_iter().map(|action_id| action_id.to_string()).collect()
}

fn emit_action(
    handler: &Option<EventHandler<String>>,
    action_id: &Option<ratcore::action_registry::ActionId>,
    is_enabled: bool,
) {
    if !is_enabled {
        return;
    }
    let Some(action_id) = action_id else {
        return;
    };
    if let Some(handler) = handler {
        handler.call(action_id.to_string());
    }
}

fn surface_kind_class(kind: ratcore::chrome_primitives::ChromeSurfaceKind) -> &'static str {
    match kind {
        ratcore::chrome_primitives::ChromeSurfaceKind::TitleBar => "met-chrome-title-bar",
        ratcore::chrome_primitives::ChromeSurfaceKind::MenuBar => "met-chrome-menu-bar",
        ratcore::chrome_primitives::ChromeSurfaceKind::Toolbar => "met-chrome-toolbar",
        ratcore::chrome_primitives::ChromeSurfaceKind::StatusBar => "met-chrome-status-bar",
        ratcore::chrome_primitives::ChromeSurfaceKind::Breadcrumbs => "met-chrome-breadcrumbs",
        ratcore::chrome_primitives::ChromeSurfaceKind::OverlayFrame => "met-chrome-overlay-frame",
        ratcore::chrome_primitives::ChromeSurfaceKind::DialogFrame => "met-chrome-dialog-frame",
    }
}

fn item_kind_class(kind: ratcore::chrome_primitives::ChromeItemKind) -> &'static str {
    match kind {
        ratcore::chrome_primitives::ChromeItemKind::Control => CONTROL_CLASS,
        ratcore::chrome_primitives::ChromeItemKind::Label => LABEL_CLASS,
        ratcore::chrome_primitives::ChromeItemKind::Separator => SEPARATOR_CLASS,
    }
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
#[path = "chrome/tests.rs"]
mod tests;
