//! Themed tabs wrapping `dioxus_primitives::tabs` plus simple data-driven tabs.
//!
//! The primitive wrapper keeps Meteorite's direct `dioxus_primitives` API.
//! `SimpleTabs` is a compatibility layer for consumers with a list of tab items
//! and an active tab id.

use dioxus::prelude::*;
mod animation_runtime;
mod behavior;
pub use animation_runtime::BrowserAnimationDiagnostic;
pub use animation_runtime::BrowserAnimationFrame;
pub use animation_runtime::MeteoriteTabsAnimationRuntime;
pub use behavior::MeteoriteTabKey;
pub use behavior::MeteoriteTabsAdapter;
pub use behavior::meteorite_tabs_adapter_receipt;
pub use behavior::normalize_meteorite_tab_key;
pub use dioxus_primitives::tabs::TabContent;
pub use dioxus_primitives::tabs::TabList;
pub use dioxus_primitives::tabs::TabTrigger;

const TABS_BASE_CLASS: &str = "met-tabs";
const SIMPLE_TABS_CONTAINER_CLASS: &str = "met-tabs-container";
const SIMPLE_TABS_VERTICAL_CLASS: &str = "met-tabs-vertical";
const SIMPLE_TABS_NAV_CLASS: &str = "met-tabs-navigation";
const SIMPLE_TABS_TAB_CLASS: &str = "met-tab";
const SIMPLE_TABS_ACTIVE_CLASS: &str = "met-active";
const SIMPLE_TABS_ICON_CLASS: &str = "met-tab-icon";
const SIMPLE_TABS_CONTENT_CLASS: &str = "met-tab-content";

#[derive(Props, Clone, PartialEq)]
pub struct TabsProps {
    /// Controlled active tab value
    pub value: ReadSignal<Option<String>>,
    /// Default active tab when uncontrolled
    #[props(default)]
    pub default_value: String,
    /// Called when the active tab changes
    #[props(default)]
    pub on_value_change: Callback<String>,
    /// Whether all tabs are disabled
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    #[props(default)]
    pub class: String,
    pub children: Element,
}

#[component]
pub fn Tabs(props: TabsProps) -> Element {
    rsx! {
        dioxus_primitives::tabs::Tabs {
            class: "{TABS_BASE_CLASS} {props.class}",
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            disabled: props.disabled,
            {props.children}
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SimpleTabItem {
    pub id: String,
    pub label: String,
    pub icon: Option<String>,
    pub content: Element,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimpleTabsClasses {
    pub container: String,
    pub vertical: String,
    pub navigation: String,
    pub tab: String,
    pub active: String,
    pub icon: String,
    pub content: String,
}

impl Default for SimpleTabsClasses {
    fn default() -> Self {
        Self {
            container: SIMPLE_TABS_CONTAINER_CLASS.to_string(),
            vertical: SIMPLE_TABS_VERTICAL_CLASS.to_string(),
            navigation: SIMPLE_TABS_NAV_CLASS.to_string(),
            tab: SIMPLE_TABS_TAB_CLASS.to_string(),
            active: SIMPLE_TABS_ACTIVE_CLASS.to_string(),
            icon: SIMPLE_TABS_ICON_CLASS.to_string(),
            content: SIMPLE_TABS_CONTENT_CLASS.to_string(),
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct SimpleTabsProps {
    /// The tabs to display.
    pub tabs: Vec<SimpleTabItem>,
    /// The currently active tab ID.
    pub active_tab: String,
    /// Tab change handler.
    pub on_tab_change: EventHandler<String>,
    /// Whether to display tabs vertically.
    #[props(default = false)]
    pub vertical: bool,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Optional test ID for E2E testing.
    #[props(default)]
    pub testid: Option<&'static str>,
    /// Class hooks for consumer compatibility.
    #[props(default)]
    pub classes: SimpleTabsClasses,
}

#[component]
pub fn SimpleTabs(props: SimpleTabsProps) -> Element {
    let container_class = simple_tabs_container_class(props.vertical, &props.class, &props.classes);
    let projection = simple_tabs_projection(&props.tabs, &props.active_tab, props.vertical);
    let projected_tabs = projection.as_ref().map_or_else(Vec::new, |value| value.tabs.clone());
    let active_panel = projection.as_ref().and_then(|value| value.panels.iter().find(|panel| panel.is_active)).cloned();
    let active_content = active_panel.as_ref().and_then(|panel| active_tab_content(&props.tabs, panel.tab_id.as_str()));
    let tabs_orientation = projection
        .as_ref()
        .map_or(ratcore::headless_components::TabsOrientation::Horizontal, |value| value.list.orientation);
    let orientation = tabs_orientation.as_str();
    let visible_ids: Vec<String> = projected_tabs
        .iter()
        .filter(|tab| !tab.is_hidden())
        .map(|tab| tab.id.as_str().to_string())
        .collect();

    rsx! {
        div {
            class: container_class,
            "data-testid": props.testid.unwrap_or_default(),
            div {
                class: "{props.classes.navigation}",
                role: "tablist",
                "aria-orientation": orientation,
                for tab in projected_tabs.iter().filter(|tab| !tab.is_hidden()) {
                    button {
                        key: "{tab.id}",
                        id: "{tab.id}",
                        role: "tab",
                        "aria-selected": tab.is_selected(),
                        "aria-controls": "{tab.panel_id}",
                        tabindex: if tab.is_focused() { "0" } else { "-1" },
                        class: simple_tab_button_class(tab.id.as_str(), &props.active_tab, &props.classes),
                        disabled: tab.is_disabled(),
                        onclick: {
                            let tab_id = tab.id.as_str().to_string();
                            move |_| props.on_tab_change.call(tab_id.clone())
                        },
                        onkeydown: {
                            let visible_ids = visible_ids.clone();
                            let tab_id = tab.id.as_str().to_string();
                            move |evt: KeyboardEvent| {
                                // Arrow keys move the selection, wrapping like the shared contract.
                                let Some(key) = crate::mounted_tabs::browser_key(&evt.key()) else {
                                    return;
                                };
                                let Some(message) = normalize_meteorite_tab_key(tabs_orientation, key) else {
                                    return;
                                };
                                let ids: Vec<&str> = visible_ids.iter().map(String::as_str).collect();
                                if let Some(target) = tab_move_target(&ids, &tab_id, message) {
                                    props.on_tab_change.call(target);
                                    evt.prevent_default();
                                }
                            }
                        },
                        if let Some(item) = props.tabs.iter().find(|item| item.id == tab.id.as_str()) {
                            if let Some(icon) = &item.icon {
                                span { class: "{props.classes.icon}", {icon.clone()} }
                            }
                        }
                        {tab.label.clone()}
                    }
                }
            }
            if let Some(panel) = active_panel {
                div {
                    class: "{props.classes.content}",
                    id: "{panel.id}",
                    role: "tabpanel",
                    "aria-labelledby": "{panel.tab_id}",
                    {active_content}
                }
            }
        }
    }
}

fn simple_tabs_container_class(vertical: bool, extra_class: &str, classes: &SimpleTabsClasses) -> String {
    let vertical_class = if vertical { classes.vertical.as_str() } else { "" };
    join_classes(&[&classes.container, vertical_class, extra_class])
}

fn simple_tab_button_class(tab_id: &str, active_tab: &str, classes: &SimpleTabsClasses) -> String {
    let active_class = if tab_id == active_tab {
        classes.active.as_str()
    } else {
        ""
    };
    join_classes(&[&classes.tab, active_class])
}

fn active_tab_content(tabs: &[SimpleTabItem], active_tab: &str) -> Option<Element> {
    tabs.iter().find(|tab| tab.id == active_tab).map(|tab| tab.content.clone())
}

/// Tab id a movement message selects from `active` among `ids`; arrows wrap like the shared
/// contract.
fn tab_move_target(ids: &[&str], active: &str, message: ratcore::headless_components::TabsMessage) -> Option<String> {
    use ratcore::headless_components::TabsMessage;

    let count = ids.len();
    let index = ids.iter().position(|id| *id == active)?;
    let target = match message {
        TabsMessage::MoveNext => (index + 1) % count,
        TabsMessage::MovePrevious => (index + count - 1) % count,
        TabsMessage::MoveFirst => 0,
        TabsMessage::MoveLast => count - 1,
        _ => return None,
    };
    (count > 1 && target != index).then(|| ids[target].to_string())
}

fn simple_tabs_projection(
    tabs: &[SimpleTabItem],
    active_tab: &str,
    is_vertical: bool,
) -> Option<ratcore::headless_components::TabsProjection> {
    let catalog = ratcore::headless_components::TabsCatalog {
        tabs: tabs
            .iter()
            .map(|tab| ratcore::headless_components::TabDescriptor {
                id: ratcore::headless_components::TabId::new(&tab.id),
                panel_id: ratcore::headless_components::TabPanelId::new(format!("panel.{}", tab.id)),
                label: tab.label.clone(),
                is_disabled: false,
                is_hidden: false,
            })
            .collect(),
        panels: tabs
            .iter()
            .map(|tab| ratcore::headless_components::TabPanelDescriptor {
                id: ratcore::headless_components::TabPanelId::new(format!("panel.{}", tab.id)),
                slot_id: ratcore::headless_components::TabSlotId::new(format!("slot.{}", tab.id)),
            })
            .collect(),
    };
    let orientation = if is_vertical {
        ratcore::headless_components::TabsOrientation::Vertical
    } else {
        ratcore::headless_components::TabsOrientation::Horizontal
    };
    ratcore::headless_components::TabsState::new(
        catalog,
        ratcore::headless_components::TabId::new(active_tab),
        ratcore::headless_components::TabId::new(active_tab),
        orientation,
        ratcore::headless_components::TabsActivationPolicy::Automatic,
    )
    .ok()
    .map(|state| ratcore::headless_components::project_tabs(&state))
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use ratcore::headless_components::TabsMessage;

    use super::*;

    const EXTRA_CLASS: &str = "consumer-tabs";
    const ACTIVE_TAB: &str = "active";
    const INACTIVE_TAB: &str = "inactive";

    #[test]
    fn simple_tabs_container_class_includes_vertical_and_extra_classes() {
        let classes = simple_tabs_container_class(true, EXTRA_CLASS, &SimpleTabsClasses::default());

        assert_eq!(classes, "met-tabs-container met-tabs-vertical consumer-tabs");
    }

    #[test]
    fn simple_tabs_container_class_omits_disabled_vertical_class() {
        let classes = simple_tabs_container_class(false, "", &SimpleTabsClasses::default());

        assert_eq!(classes, "met-tabs-container");
    }

    #[test]
    fn simple_tab_button_class_marks_active_tab() {
        let classes = simple_tab_button_class(ACTIVE_TAB, ACTIVE_TAB, &SimpleTabsClasses::default());

        assert_eq!(classes, "met-tab met-active");
    }

    #[test]
    fn simple_tab_button_class_omits_active_class_for_inactive_tab() {
        let classes = simple_tab_button_class(INACTIVE_TAB, ACTIVE_TAB, &SimpleTabsClasses::default());

        assert_eq!(classes, "met-tab");
    }

    #[test]
    fn simple_tabs_consumes_shared_orientation_and_slot_projection() {
        let tabs = simple_items();
        let projection = simple_tabs_projection(&tabs, "overview", true).expect("valid tabs");

        assert_eq!(projection.list.orientation, ratcore::headless_components::TabsOrientation::Vertical);
        assert_eq!(projection.tabs[0].id.as_str(), "overview");
        assert_eq!(projection.panels[0].slot_id.as_str(), "slot.overview");
        assert!(projection.panels[0].is_active);
    }

    #[test]
    fn simple_tabs_fails_closed_on_duplicate_or_unknown_active_identity() {
        let mut duplicate = simple_items();
        duplicate.push(duplicate[0].clone());

        assert!(simple_tabs_projection(&duplicate, "overview", false).is_none());
        assert!(simple_tabs_projection(&simple_items(), "missing", false).is_none());
    }

    fn simple_items() -> Vec<SimpleTabItem> {
        vec![
            SimpleTabItem {
                id: "overview".to_string(),
                label: "Overview".to_string(),
                content: rsx! { span { "Overview panel" } },
                icon: None,
            },
            SimpleTabItem {
                id: "history".to_string(),
                label: "History".to_string(),
                content: rsx! { span { "History panel" } },
                icon: None,
            },
        ]
    }

    #[test]
    fn arrow_keys_move_between_tabs_and_wrap_like_the_shared_contract() {
        let ids = ["overview", "changes", "history"];

        assert_eq!(tab_move_target(&ids, "overview", TabsMessage::MoveNext), Some("changes".to_string()));
        assert_eq!(tab_move_target(&ids, "history", TabsMessage::MoveNext), Some("overview".to_string()));
        assert_eq!(tab_move_target(&ids, "overview", TabsMessage::MovePrevious), Some("history".to_string()));
        assert_eq!(tab_move_target(&ids, "changes", TabsMessage::MoveFirst), Some("overview".to_string()));
        assert_eq!(tab_move_target(&ids, "changes", TabsMessage::MoveLast), Some("history".to_string()));
        // A single tab has nowhere to move.
        assert_eq!(tab_move_target(&["only"], "only", TabsMessage::MoveNext), None);
        // An active tab that is not in the list cannot be moved from.
        assert_eq!(tab_move_target(&ids, "gone", TabsMessage::MoveNext), None);
    }
}
