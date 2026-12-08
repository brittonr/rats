//! Controlled responsive navigation rail and page header.
//!
//! Navigation items are real links, never tabs. Accepted pin/drawer state is
//! caller-owned; hover/focus expansion is renderer-local transient state and
//! never writes back. Preference persistence, viewport observation and route
//! selection remain application responsibilities.

use dioxus::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_NAV_RAIL_INSTANCE: AtomicUsize = AtomicUsize::new(0);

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

fn navigation_rail_instance_id(raw: usize) -> String {
    format!("met-nav-rail-instance-{raw}")
}

/// Renderer-local focus depth. Focus moving between children emits a focusout
/// before the next focusin; only leaving the rail entirely collapses expansion.
pub fn focus_depth_after(current: i32, gained: bool) -> i32 {
    if gained {
        current.saturating_add(1)
    } else {
        current.saturating_sub(1).max(0)
    }
}

/// Focus entry, Tab trap and restoration for the mounted drawer. The drawer
/// stores the previously focused element per instance and restores it on close
/// or unmount.
#[cfg(any(target_arch = "wasm32", test))]
fn navigation_drawer_focus_eval(instance: &str, open: bool) -> String {
    let selector = format!("[data-nav-rail-instance=\"{instance}\"]");
    if open {
        format!(
            "(()=>{{const key='{instance}';window.__metNavRailFocus=window.__metNavRailFocus||{{}};if(!window.__metNavRailFocus[key])window.__metNavRailFocus[key]=document.activeElement;const root=document.querySelector('{selector}');if(!root)return;root.focus();if(root.__metNavRailTrap)return;root.__metNavRailTrap=(event)=>{{if(event.key!=='Tab')return;const nodes=[...root.querySelectorAll('a[href],button:not([disabled]),input:not([disabled]),[tabindex]:not([tabindex=\"-1\"])')].filter((element)=>element.tabIndex>=0);if(!nodes.length){{event.preventDefault();return;}}const current=nodes.indexOf(document.activeElement);const next=event.shiftKey?(current<=0?nodes.length-1:current-1):(current===nodes.length-1?0:current+1);event.preventDefault();nodes[next].focus();}};root.addEventListener('keydown',root.__metNavRailTrap);}})()"
        )
    } else {
        format!(
            "(()=>{{const key='{instance}';const root=document.querySelector('{selector}');if(root&&root.__metNavRailTrap){{root.removeEventListener('keydown',root.__metNavRailTrap);delete root.__metNavRailTrap;}}const target=window.__metNavRailFocus?.[key];if(target&&document.contains(target))target.focus();delete window.__metNavRailFocus?.[key];}})()"
        )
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
    let instance = use_hook(|| navigation_rail_instance_id(NEXT_NAV_RAIL_INSTANCE.fetch_add(1, Ordering::Relaxed)));
    let mut hovered = use_signal(|| false);
    let mut focus_depth = use_signal(|| 0_i32);
    let visual = navigation_rail_visual(props.layout, props.pinned, props.drawer_open, hovered());
    let class = rail_classes(visual, &props.class);
    let on_intent = props.on_intent;
    let drawer = visual == NavigationRailVisual::Drawer;
    let pin_label = if props.pinned { "Unpin navigation" } else { "Pin navigation" };

    #[cfg(target_arch = "wasm32")]
    {
        let effect_instance = instance.clone();
        use_effect(use_reactive((&props.drawer_open,), move |(open,)| {
            let _ = dioxus::document::eval(&navigation_drawer_focus_eval(&effect_instance, open));
        }));
        let drop_instance = instance.clone();
        use_drop(move || {
            let _ = dioxus::document::eval(&navigation_drawer_focus_eval(&drop_instance, false));
        });
    }

    rsx! {
        if drawer {
            div {
                class: "met-nav-rail-drawer-backdrop",
                onclick: move |_| emit(on_intent, NavigationRailIntent::CloseDrawer),
            }
        }
        nav {
            class: "{class}",
            "data-nav-rail-instance": "{instance}",
            role: if drawer { "dialog" } else { "navigation" },
            "aria-modal": if drawer { Some("true") } else { None },
            tabindex: "-1",
            "aria-label": "{props.label}",
            "data-visual": match visual {
                NavigationRailVisual::Compact => "compact",
                NavigationRailVisual::Expanded => "expanded",
                NavigationRailVisual::Pinned => "pinned",
                NavigationRailVisual::Drawer => "drawer",
            },
            onmouseenter: move |_| hovered.set(true),
            onmouseleave: move |_| hovered.set(false),
            onfocusin: move |_| {
                focus_depth.set(focus_depth_after(focus_depth(), true));
                hovered.set(true);
            },
            onfocusout: move |_| {
                let next = focus_depth_after(focus_depth(), false);
                focus_depth.set(next);
                if next == 0 {
                    hovered.set(false);
                }
            },
            onkeydown: move |event: KeyboardEvent| {
                if drawer && !event.is_composing() && matches!(event.key(), Key::Escape) {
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

    #[test]
    fn focus_moving_between_children_does_not_collapse_the_rail() {
        assert_eq!(focus_depth_after(0, true), 1);
        assert_eq!(focus_depth_after(1, true), 2);
        assert_eq!(focus_depth_after(2, false), 1);
        assert_eq!(focus_depth_after(1, false), 0);
        assert_eq!(focus_depth_after(0, false), 0, "stray focusout stays collapsed");
    }

    #[test]
    fn drawer_focus_entry_traps_tab_and_restores_the_previous_element() {
        let open = navigation_drawer_focus_eval("met-nav-rail-instance-7", true);
        assert!(open.contains("[data-nav-rail-instance=\"met-nav-rail-instance-7\"]"));
        assert!(
            open.contains("if(!window.__metNavRailFocus[key])window.__metNavRailFocus[key]=document.activeElement"),
            "focusing the drawer re-renders the rail; an unconditional store would replace the opener with the drawer itself"
        );
        assert!(open.contains("root.focus()"));
        assert!(open.contains("event.key!=='Tab'"));
        assert!(open.contains("addEventListener('keydown'"));

        let close = navigation_drawer_focus_eval("met-nav-rail-instance-7", false);
        assert!(close.contains("removeEventListener('keydown'"));
        assert!(close.contains("document.contains(target)"));
        assert!(close.contains("target.focus()"));
        assert!(close.contains("delete window.__metNavRailFocus"));
    }
}
