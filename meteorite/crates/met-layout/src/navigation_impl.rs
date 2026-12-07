//! Controlled responsive navigation rail and page header.
//!
//! Navigation items are real links, never tabs. Accepted pin/drawer state is
//! caller-owned; hover/focus expansion is renderer-local transient state and
//! never writes back. Preference persistence, viewport observation and route
//! selection remain application responsibilities.

use dioxus::prelude::*;

const RAIL_CLASS: &str = "met-nav-rail";
const COMPACT_CLASS: &str = "met-nav-rail--compact";
const EXPANDED_CLASS: &str = "met-nav-rail--expanded";
const PINNED_CLASS: &str = "met-nav-rail--pinned";
const DRAWER_CLASS: &str = "met-nav-rail--drawer";
const HOVERED_CLASS: &str = "met-nav-rail--hovered";
const ITEM_CLASS: &str = "met-nav-rail-item";
const LABEL_CLASS: &str = "met-nav-rail-label";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavigationRailLayout {
    #[default]
    Rail,
    Drawer,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NavigationRailItem {
    pub id: String,
    pub label: String,
    pub href: String,
    pub icon: Option<Element>,
    /// Caller-supplied current-page indication.
    pub current: bool,
}

impl NavigationRailItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, href: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), href: href.into(), icon: None, current: false }
    }

    pub fn with_icon(mut self, icon: Element) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn current(mut self) -> Self {
        self.current = true;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationRailIntent {
    /// Requested accepted pin state.
    TogglePin { next: bool },
    OpenDrawer,
    CloseDrawer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationRailVisual {
    Compact,
    Expanded,
    Pinned,
    Drawer,
}

/// Resolve the rendered visual state from accepted props plus transient
/// hover/focus expansion. Drawer layout always wins over rail expansion.
pub fn navigation_rail_visual(
    layout: NavigationRailLayout,
    pinned: bool,
    drawer_open: bool,
    hovered_or_focused: bool,
) -> NavigationRailVisual {
    match layout {
        NavigationRailLayout::Drawer if drawer_open => NavigationRailVisual::Drawer,
        NavigationRailLayout::Drawer => NavigationRailVisual::Compact,
        NavigationRailLayout::Rail if pinned => NavigationRailVisual::Pinned,
        NavigationRailLayout::Rail if hovered_or_focused => NavigationRailVisual::Expanded,
        NavigationRailLayout::Rail => NavigationRailVisual::Compact,
    }
}

fn rail_classes(visual: NavigationRailVisual, extra_class: &str) -> String {
    let state_class = match visual {
        NavigationRailVisual::Compact => COMPACT_CLASS,
        NavigationRailVisual::Expanded => EXPANDED_CLASS,
        NavigationRailVisual::Pinned => PINNED_CLASS,
        NavigationRailVisual::Drawer => DRAWER_CLASS,
    };
    let hovered = if visual == NavigationRailVisual::Expanded { HOVERED_CLASS } else { "" };
    join_classes(&[RAIL_CLASS, state_class, hovered, extra_class])
}

#[derive(Props, Clone, PartialEq)]
pub struct NavigationRailProps {
    pub items: Vec<NavigationRailItem>,
    #[props(default)]
    pub layout: NavigationRailLayout,
    #[props(default)]
    pub pinned: bool,
    #[props(default)]
    pub drawer_open: bool,
    #[props(default)]
    pub on_intent: Option<EventHandler<NavigationRailIntent>>,
    #[props(default = "Primary".to_string())]
    pub label: String,
    #[props(default)]
    pub header: Option<Element>,
    #[props(default)]
    pub footer: Option<Element>,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn NavigationRail(props: NavigationRailProps) -> Element {
    let mut hovered = use_signal(|| false);
    let visual = navigation_rail_visual(props.layout, props.pinned, props.drawer_open, hovered());
    let class = rail_classes(visual, &props.class);
    let on_intent = props.on_intent;
    let drawer = visual == NavigationRailVisual::Drawer;
    let pin_label = if props.pinned { "Unpin navigation" } else { "Pin navigation" };

    rsx! {
        if drawer {
            div {
                class: "met-nav-rail-drawer-backdrop",
                onclick: move |_| emit(on_intent, NavigationRailIntent::CloseDrawer),
            }
        }
        nav {
            class: "{class}",
            "aria-label": "{props.label}",
            "data-visual": match visual {
                NavigationRailVisual::Compact => "compact",
                NavigationRailVisual::Expanded => "expanded",
                NavigationRailVisual::Pinned => "pinned",
                NavigationRailVisual::Drawer => "drawer",
            },
            onmouseenter: move |_| hovered.set(true),
            onmouseleave: move |_| hovered.set(false),
            onfocusin: move |_| hovered.set(true),
            onfocusout: move |_| hovered.set(false),
            onkeydown: move |event: KeyboardEvent| {
                if drawer && matches!(event.key(), Key::Escape) {
                    event.prevent_default();
                    emit(on_intent, NavigationRailIntent::CloseDrawer);
                }
            },
            if let Some(header) = props.header.clone() {
                div { class: "met-nav-rail-header", {header} }
            }
            if drawer {
                button {
                    r#type: "button",
                    class: "met-nav-rail-close",
                    "aria-label": "Close navigation",
                    onclick: move |_| emit(on_intent, NavigationRailIntent::CloseDrawer),
                    "✕"
                }
            } else {
                button {
                    r#type: "button",
                    class: "met-nav-rail-pin",
                    "aria-pressed": if props.pinned { "true" } else { "false" },
                    "aria-label": "{pin_label}",
                    onclick: {
                        let next = !props.pinned;
                        move |_| emit(on_intent, NavigationRailIntent::TogglePin { next })
                    },
                    if props.pinned { "Unpin" } else { "Pin" }
                }
            }
            ul { class: "met-nav-rail-items",
                for item in props.items.iter() {
                    {
                        let item_id = item.id.clone();
                        let label = item.label.clone();
                        let href = item.href.clone();
                        let current = item.current;
                        rsx! {
                            li { key: "{item_id}", class: "met-nav-rail-item-wrapper",
                                a {
                                    class: "{ITEM_CLASS}",
                                    href: "{href}",
                                    "aria-current": if current { "page" } else { "false" },
                                    "aria-label": "{label}",
                                    title: "{label}",
                                    if let Some(icon) = item.icon.clone() {
                                        span { class: "met-nav-rail-icon", "aria-hidden": "true", {icon} }
                                    }
                                    span { class: "{LABEL_CLASS}", "{label}" }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(footer) = props.footer.clone() {
                div { class: "met-nav-rail-footer", {footer} }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct PageHeaderProps {
    pub title: String,
    #[props(default)]
    pub eyebrow: Option<String>,
    #[props(default)]
    pub description: Option<String>,
    #[props(default)]
    pub actions: Option<Element>,
    #[props(default)]
    pub decoration: Option<Element>,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn PageHeader(props: PageHeaderProps) -> Element {
    let class = join_classes(&["met-page-header", &props.class]);

    rsx! {
        header { class: "{class}",
            if let Some(decoration) = props.decoration.clone() {
                div { class: "met-page-header-decoration", {decoration} }
            }
            if let Some(eyebrow) = &props.eyebrow {
                p { class: "met-page-header-eyebrow", "{eyebrow}" }
            }
            h1 { class: "met-page-header-title", "{props.title}" }
            if let Some(description) = &props.description {
                p { class: "met-page-header-description", "{description}" }
            }
            if let Some(actions) = props.actions.clone() {
                div { class: "met-page-header-actions", {actions} }
            }
        }
    }
}

fn emit(handler: Option<EventHandler<NavigationRailIntent>>, intent: NavigationRailIntent) {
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
    fn drawer_layout_wins_over_hover_expansion() {
        assert_eq!(
            navigation_rail_visual(NavigationRailLayout::Drawer, true, true, true),
            NavigationRailVisual::Drawer
        );
        assert_eq!(
            navigation_rail_visual(NavigationRailLayout::Drawer, true, false, true),
            NavigationRailVisual::Compact
        );
    }

    #[test]
    fn pinned_rail_never_collapses_on_hover_loss() {
        assert_eq!(
            navigation_rail_visual(NavigationRailLayout::Rail, true, false, false),
            NavigationRailVisual::Pinned
        );
        assert_eq!(
            navigation_rail_visual(NavigationRailLayout::Rail, false, false, true),
            NavigationRailVisual::Expanded
        );
        assert_eq!(
            navigation_rail_visual(NavigationRailLayout::Rail, false, false, false),
            NavigationRailVisual::Compact
        );
    }

    #[test]
    fn rail_classes_include_state_and_consumer_class() {
        assert_eq!(
            rail_classes(NavigationRailVisual::Pinned, "kiln-shell"),
            "met-nav-rail met-nav-rail--pinned kiln-shell"
        );
        assert_eq!(
            rail_classes(NavigationRailVisual::Expanded, ""),
            "met-nav-rail met-nav-rail--expanded met-nav-rail--hovered"
        );
    }

    #[test]
    fn nav_items_are_links_with_current_page_indication() {
        let item = NavigationRailItem::new("runs", "Runs", "/runs").current();

        assert_eq!(item.href, "/runs");
        assert!(item.current);
        assert!(item.icon.is_none());
    }
}
