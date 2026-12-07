//! Dioxus rendering for the leader key popup.

use dioxus::prelude::*;
use ratcore::leaderkey::LeaderAction;
use ratcore::leaderkey::LeaderMenu;
use ratcore::leaderkey::MenuInput;

/// Convert a Dioxus `Key` into a `MenuInput`.
///
/// A modifier key on its own is no input at all: the browser reports Shift
/// before the character it modifies, and treating it as `Other` would dismiss
/// the menu before a shifted item key (`S`, `?`) could arrive.
///
/// Only an unmodified or Shift-modified character and an unmodified Escape are menu keys
/// (`docs/backend-neutral-input.md`): a Control, Alt or Meta chord (Ctrl+S, Cmd+S) is
/// `Other`, which closes the menu, instead of being guessed as its character and running
/// the item bound to it; the terminal version makes the same choice.
pub(crate) fn key_to_input(key: &Key, modifiers: Modifiers) -> Option<MenuInput> {
    match key {
        Key::Shift
        | Key::Control
        | Key::Alt
        | Key::AltGraph
        | Key::Meta
        | Key::Super
        | Key::Hyper
        | Key::CapsLock
        | Key::Fn
        | Key::FnLock
        | Key::NumLock
        | Key::ScrollLock
        | Key::Symbol
        | Key::SymbolLock => None,
        Key::Escape if modifiers.is_empty() => Some(MenuInput::Escape),
        Key::Character(s) if !modifiers.intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::META) => {
            let mut chars = s.chars();
            match (chars.next(), chars.next()) {
                (Some(ch), None) => Some(MenuInput::Char(ch)),
                _ => Some(MenuInput::Other),
            }
        }
        _ => Some(MenuInput::Other),
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct LeaderKeyOverlayProps<A: Clone + PartialEq + 'static> {
    /// The leader menu state (caller owns the Signal).
    pub menu: Signal<LeaderMenu<A>>,
    /// Called when a non-submenu action is triggered.
    #[props(default)]
    pub on_action: EventHandler<LeaderAction<A>>,
    /// Called when a Command action is triggered (convenience shorthand).
    #[props(default)]
    pub on_command: EventHandler<String>,
    #[props(default)]
    pub class: String,
}

/// Leader key popup overlay.
///
/// Renders a centered popup showing the current menu level's items.
/// Captures keyboard events when visible. Calls `on_action` or
/// `on_command` when an item is selected.
#[component]
pub fn LeaderKeyOverlay<A: Clone + PartialEq + 'static>(props: LeaderKeyOverlayProps<A>) -> Element {
    let mut menu = props.menu;

    // `autofocus` only runs on initial document load; focus the dynamically
    // mounted backdrop so its key handler receives Escape and menu keys.
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        let visible = menu.read().visible;
        if visible {
            let _ = dioxus::document::eval("document.querySelector('.met-leader-backdrop')?.focus();");
        }
    });

    if !menu.read().visible {
        return rsx! {};
    }

    // Snapshot current level for rendering (avoids borrow across rsx).
    let current_items: Vec<(char, String, bool)> = menu
        .read()
        .current()
        .map(|def| {
            def.items
                .iter()
                .map(|item| {
                    let is_submenu = matches!(item.action, ratcore::leaderkey::LeaderAction::Submenu(_));
                    (item.key, item.label.clone(), is_submenu)
                })
                .collect()
        })
        .unwrap_or_default();

    let breadcrumb: Vec<String> = menu.read().breadcrumb().to_vec();
    let title = if breadcrumb.is_empty() {
        "Space".to_string()
    } else {
        format!("Space › {}", breadcrumb.join(" › "))
    };

    let depth = menu.read().depth();
    let hint = if depth > 0 { "esc back" } else { "esc close" };

    rsx! {
        div {
            class: "met-leader-backdrop {props.class}",
            tabindex: "0",
            autofocus: true,

            // Capture all keys while menu is open
            onkeydown: move |evt: KeyboardEvent| {
                evt.prevent_default();
                evt.stop_propagation();
                let Some(input) = key_to_input(&evt.key(), evt.modifiers()) else {
                    return;
                };
                let result = menu.write().handle_input(input);

                if let Some(action) = result {
                    if let LeaderAction::Command(cmd) = &action {
                        props.on_command.call(cmd.clone());
                    }
                    props.on_action.call(action);
                }
            },

            // Click backdrop to close
            onclick: move |_| {
                menu.write().close();
            },

            // Popup panel
            div {
                class: "met-leader-panel",
                onclick: move |evt: MouseEvent| evt.stop_propagation(),

                // Title bar
                div {
                    class: "met-leader-title",
                    "{title}"
                }

                // Items
                div {
                    class: "met-leader-items",
                    for (key, label, is_submenu) in current_items {
                        div {
                            class: "met-leader-item",
                            onclick: {
                                move |_| {
                                    let result = menu.write().handle_char(key);
                                    if let Some(action) = result {
                                        if let LeaderAction::Command(cmd) = &action {
                                            props.on_command.call(cmd.clone());
                                        }
                                        props.on_action.call(action);
                                    }
                                }
                            },
                            span { class: "met-leader-key", "{key}" }
                            span { class: "met-leader-label",
                                "{label}"
                                if is_submenu { "…" }
                            }
                        }
                    }
                }

                // Hint
                div {
                    class: "met-leader-hint",
                    "{hint}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_modifier_keys_are_not_menu_input() {
        for key in [Key::Shift, Key::Control, Key::Alt, Key::Meta, Key::CapsLock] {
            assert_eq!(key_to_input(&key, Modifiers::empty()), None, "{key:?}");
        }
    }

    #[test]
    fn characters_escape_and_other_keys_map_to_menu_input() {
        let none = Modifiers::empty();
        assert_eq!(key_to_input(&Key::Character("s".to_string()), none), Some(MenuInput::Char('s')));
        assert_eq!(key_to_input(&Key::Character("S".to_string()), none), Some(MenuInput::Char('S')));
        assert_eq!(key_to_input(&Key::Escape, none), Some(MenuInput::Escape));
        assert_eq!(key_to_input(&Key::ArrowDown, none), Some(MenuInput::Other));
    }

    #[test]
    fn control_alt_and_meta_chords_are_not_menu_characters() {
        let character = Key::Character("s".to_string());
        for chord in [
            Modifiers::CONTROL,
            Modifiers::ALT,
            Modifiers::META,
            Modifiers::CONTROL | Modifiers::SHIFT,
        ] {
            assert_eq!(key_to_input(&character, chord), Some(MenuInput::Other), "{chord:?}");
            assert_eq!(key_to_input(&Key::Escape, chord), Some(MenuInput::Other), "escape {chord:?}");
        }
        // Shift alone still selects a shifted item key, but modifies Escape into no menu key.
        let shifted = Key::Character("S".to_string());
        assert_eq!(key_to_input(&shifted, Modifiers::SHIFT), Some(MenuInput::Char('S')));
        assert_eq!(key_to_input(&Key::Escape, Modifiers::SHIFT), Some(MenuInput::Other));
    }
}
