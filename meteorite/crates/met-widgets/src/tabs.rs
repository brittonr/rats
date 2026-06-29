//! Themed tabs wrapping `dioxus_primitives::tabs` plus simple data-driven tabs.
//!
//! The primitive wrapper keeps Meteorite's direct `dioxus_primitives` API.
//! `SimpleTabs` is a compatibility layer for consumers with a list of tab items
//! and an active tab id.

use dioxus::prelude::*;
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
    let active_content = active_tab_content(&props.tabs, &props.active_tab);

    rsx! {
        div {
            class: "{container_class}",
            "data-testid": props.testid.unwrap_or_default(),
            div { class: "{props.classes.navigation}",
                for tab in props.tabs.iter() {
                    button {
                        key: "{tab.id}",
                        class: simple_tab_button_class(&tab.id, &props.active_tab, &props.classes),
                        onclick: {
                            let tab_id = tab.id.clone();
                            move |_| props.on_tab_change.call(tab_id.clone())
                        },
                        if let Some(icon) = &tab.icon {
                            span { class: "{props.classes.icon}", {icon.clone()} }
                        }
                        {tab.label.clone()}
                    }
                }
            }
            div { class: "{props.classes.content}", {active_content} }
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

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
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
}
