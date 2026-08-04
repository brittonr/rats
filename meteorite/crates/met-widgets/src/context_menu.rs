//! Context menu component.
//!
//! Wraps arbitrary content and shows a menu on right-click.

use std::rc::Rc;

use dioxus::prelude::*;

const INITIAL_CONTEXT_MENU_X: f64 = 0.0;
const INITIAL_CONTEXT_MENU_Y: f64 = 0.0;
const CONTEXT_ROOT_STYLE: &str = "display: flex; width: 100%; height: 100%;";
const BACKDROP_STYLE: &str = "position: fixed; top: 0; left: 0; width: 100vw; height: 100vh; z-index: 999;";
const CONTEXT_MENU_CLASS: &str = "met-context-menu";
const CONTEXT_MENU_ITEM_CLASS: &str = "met-context-menu-item";
const CONTEXT_MENU_STYLE_PREFIX: &str = "position: absolute; background: var(--color-bg-primary); border: 1px solid var(--color-border); box-shadow: 2px 2px 5px var(--color-shadow); padding: 0.5rem 0; z-index: 1000; left: ";
const CONTEXT_MENU_STYLE_MIDDLE: &str = "px; top: ";
const CONTEXT_MENU_STYLE_SUFFIX: &str = "px; background-color: var(--color-background); color: var(--color-text);";
const CONTEXT_MENU_ITEM_STYLE: &str = "padding: 0.5rem 1rem; cursor: pointer; user-select: none; transition: background-color 0.2s ease; color: var(--color-text);";

/// A menu item for the context menu.
#[derive(Clone)]
pub struct ContextMenuItem {
    /// Display label for the menu item.
    pub label: String,
    /// The action to execute when clicked.
    pub action: Rc<dyn Fn()>,
}

impl ContextMenuItem {
    /// Create a new menu item.
    pub fn new(label: impl Into<String>, action: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            action: Rc::new(action),
        }
    }

    /// Execute the menu item's action.
    pub fn execute(&self) {
        (self.action)();
    }
}

impl PartialEq for ContextMenuItem {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label
    }
}

impl std::fmt::Debug for ContextMenuItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ContextMenuItem")
            .field("label", &self.label)
            .field("action", &"<function>")
            .finish()
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct ContextMenuProps {
    pub children: Element,
    pub items: Vec<ContextMenuItem>,
    #[props(default = CONTEXT_MENU_CLASS.to_string())]
    pub menu_class: String,
    #[props(default = CONTEXT_MENU_ITEM_CLASS.to_string())]
    pub item_class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
}

#[component]
pub fn ContextMenu(props: ContextMenuProps) -> Element {
    let mut visible = use_signal(|| false);
    let mut position = use_signal(|| (INITIAL_CONTEXT_MENU_X, INITIAL_CONTEXT_MENU_Y));
    let items = use_signal(|| props.items.clone());
    let mut hide_menu = move || visible.set(false);

    rsx! {
        div {
            style: CONTEXT_ROOT_STYLE,
            oncontextmenu: move |evt| {
                evt.prevent_default();
                let coords = evt.data().client_coordinates();
                position.set((coords.x, coords.y));
                visible.set(true);
            },
            {props.children}
            if (*visible)() {
                div {
                    style: BACKDROP_STYLE,
                    onclick: move |_| { hide_menu(); },
                    div {
                        class: "{props.menu_class}",
                        "data-testid": props.testid.unwrap_or_default(),
                        style: context_menu_style(position()),
                        onmousedown: move |evt| { evt.stop_propagation(); },
                        for item in items().clone() {
                            div {
                                key: "{item.label}",
                                class: "{props.item_class}",
                                style: CONTEXT_MENU_ITEM_STYLE,
                                onclick: move |_| {
                                    item.execute();
                                    hide_menu();
                                },
                                "{item.label}"
                            }
                        }
                    }
                }
            }
        }
    }
}

fn context_menu_style(position: (f64, f64)) -> String {
    format!(
        "{CONTEXT_MENU_STYLE_PREFIX}{}{CONTEXT_MENU_STYLE_MIDDLE}{}{CONTEXT_MENU_STYLE_SUFFIX}",
        position.0, position.1
    )
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    const MENU_LABEL: &str = "Copy";
    const OTHER_LABEL: &str = "Paste";
    const STYLE_X: f64 = 12.0;
    const STYLE_Y: f64 = 24.0;

    #[test]
    fn context_menu_items_compare_by_label() {
        let first = ContextMenuItem::new(MENU_LABEL, || {});
        let second = ContextMenuItem::new(MENU_LABEL, || {});
        let other = ContextMenuItem::new(OTHER_LABEL, || {});

        assert_eq!(first, second);
        assert_ne!(first, other);
    }

    #[test]
    fn context_menu_item_executes_action() {
        let called = Rc::new(Cell::new(false));
        let called_for_action = called.clone();
        let item = ContextMenuItem::new(MENU_LABEL, move || called_for_action.set(true));

        item.execute();

        assert!(called.get());
    }

    #[test]
    fn context_menu_style_places_menu_at_position() {
        let style = context_menu_style((STYLE_X, STYLE_Y));

        assert!(style.contains("left: 12"));
        assert!(style.contains("top: 24"));
    }
}
