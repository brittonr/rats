//! Focused mounted-browser command palette fixture over the production palette.
//!
//! The surface is intentionally palette-only. It mounts the production
//! `CommandPalette` with caller-owned open state and records the accepted
//! `on_select` and `on_close` callbacks. Search, highlighting, navigation, and
//! activation stay in the production component and its shared reducer; the
//! fixture never restates them.

use dioxus::prelude::*;
use ratcore::action_registry::ActionId;

use crate::palette::CommandPalette;
use crate::palette::PaletteItem;

const FIXTURE_ID: &str = "mounted-command-palette.meteorite.v1";

/// Mounts the closed production command palette used by Chromium evidence.
#[component]
pub fn BrowserMountedCommandPaletteFixture() -> Element {
    let mut mounted = use_signal(|| true);
    let mut lifecycle = use_signal(|| "mounted");
    rsx! {
        section {
            id: "mounted-command-palette-runtime-fixture",
            "data-mounted-command-palette-fixture": FIXTURE_ID,
            "data-mounted-command-palette-ready": "true",
            "data-mounted-command-palette-lifecycle": lifecycle(),
            if mounted() {
                MountedCommandPaletteInstance {
                    on_cleanup: move |_| {
                        mounted.set(false);
                        lifecycle.set("cleaned");
                    }
                }
            } else {
                output {
                    id: "mounted-command-palette-cleanup-marker",
                    "data-mounted-command-palette-cleanup": "pass",
                    "cleaned"
                }
                button {
                    id: "mounted-command-palette-remount",
                    onclick: move |_| {
                        mounted.set(true);
                        lifecycle.set("remounted");
                    },
                    "Remount command palette fixture"
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct MountedCommandPaletteInstanceProps {
    on_cleanup: EventHandler<()>,
}

#[component]
fn MountedCommandPaletteInstance(props: MountedCommandPaletteInstanceProps) -> Element {
    let mut open = use_signal(|| false);
    let mut opens = use_signal(|| 0_u32);
    let mut selections = use_signal(|| 0_u32);
    let mut closes = use_signal(|| 0_u32);
    let mut last_selection = use_signal(String::new);
    let items = use_hook(palette_items);

    rsx! {
        div {
            id: "mounted-command-palette-instance",
            "data-palette-open": flag(open()),
            "data-palette-opens": "{opens()}",
            "data-palette-selections": "{selections()}",
            "data-palette-closes": "{closes()}",
            "data-palette-last-selection": "{last_selection()}",
            button {
                id: "mounted-command-palette-open",
                onclick: move |_| {
                    opens.set(opens() + 1);
                    open.set(true);
                },
                "Open command palette"
            }
            CommandPalette {
                open: open(),
                items: items.clone(),
                on_select: move |action: ActionId| {
                    selections.set(selections() + 1);
                    last_selection.set(action.as_str().to_string());
                    open.set(false);
                },
                on_close: move |_| {
                    closes.set(closes() + 1);
                    open.set(false);
                },
            }
            button {
                id: "mounted-command-palette-cleanup",
                onclick: move |_| props.on_cleanup.call(()),
                "Cleanup mounted command palette fixture"
            }
        }
    }
}

fn palette_items() -> Vec<PaletteItem> {
    vec![
        PaletteItem::new("action.save", "Save file").shortcut("Ctrl+S"),
        PaletteItem::new("action.open", "Open file").shortcut("Ctrl+O"),
        PaletteItem::new("action.build", "Build workspace").disabled("build already running"),
    ]
}

fn flag(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn fixture_items_include_one_disabled_action() {
        let items = palette_items();
        assert_eq!(items.len(), 3);
        assert!(items[2].disabled_reason.is_some());
        assert!(items[..2].iter().all(|item| item.disabled_reason.is_none()));
    }

    #[test]
    fn fixture_ids_are_stable_action_identities() {
        let ids = palette_items().into_iter().map(|item| item.id).collect::<BTreeSet<_>>();
        assert_eq!(ids.len(), 3);
        assert!(ids.contains(&ActionId::new("action.save")));
    }
}
