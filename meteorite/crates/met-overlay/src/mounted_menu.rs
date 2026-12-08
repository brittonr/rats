//! Focused mounted-browser menu fixture over the production context menu.
//!
//! This surface is intentionally menu-only. It composes the production
//! `met-overlay` context menu with its primitive trigger, content, and items and
//! exposes stable fixture ids plus bounded callback counters. It provides no
//! arbitrary DOM query, selector language, or reusable automation API.
//!
//! The menu state is caller-controlled through one stable `Memo<Option<bool>>`
//! so the primitive's controlled-open memo observes changes. Selection stays in
//! the primitive: the fixture only records the accepted `on_select` callback
//! and never restates the menu's navigation or dismissal rules.

use dioxus::prelude::*;

use crate::context_menu::ContextMenu;
use crate::context_menu::ContextMenuContent;
use crate::context_menu::ContextMenuItem;
use crate::context_menu::ContextMenuTrigger;

const FIXTURE_ID: &str = "mounted-menu.meteorite.v1";

/// Mounts the closed production context menu used by Chromium evidence.
#[component]
pub fn BrowserMountedMenuFixture() -> Element {
    let mut mounted = use_signal(|| true);
    let mut lifecycle = use_signal(|| "mounted");
    rsx! {
        section {
            id: "mounted-menu-runtime-fixture",
            "data-mounted-menu-fixture": FIXTURE_ID,
            "data-mounted-menu-ready": "true",
            "data-mounted-menu-lifecycle": lifecycle(),
            if mounted() {
                MountedMenuInstance {
                    on_cleanup: move |_| {
                        mounted.set(false);
                        lifecycle.set("cleaned");
                    }
                }
            } else {
                output {
                    id: "mounted-menu-cleanup-marker",
                    "data-mounted-menu-cleanup": "pass",
                    "cleaned"
                }
                button {
                    id: "mounted-menu-remount",
                    onclick: move |_| {
                        mounted.set(true);
                        lifecycle.set("remounted");
                    },
                    "Remount menu fixture"
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct MountedMenuInstanceProps {
    on_cleanup: EventHandler<()>,
}

#[component]
fn MountedMenuInstance(props: MountedMenuInstanceProps) -> Element {
    let mut open = use_signal(|| false);
    let mut open_changes = use_signal(|| 0_u32);
    let mut selections = use_signal(|| 0_u32);
    let mut last_selection = use_signal(String::new);
    let mut actions = use_signal(|| 0_u32);
    let mut disabled_callbacks = use_signal(|| 0_u32);
    let mut context_events = use_signal(|| 0_u32);
    // One stable readable signal keeps the primitive's controlled-open memo
    // subscribed to the caller's state across renders.
    let open_read = use_memo(move || Some(open()));
    let open_flag = flag(open());

    rsx! {
        div {
            id: "mounted-menu-instance",
            "data-menu-open": open_flag,
            "data-menu-open-changes": "{open_changes()}",
            "data-menu-selections": "{selections()}",
            "data-menu-last-selection": "{last_selection()}",
            "data-menu-actions": "{actions()}",
            "data-menu-disabled-callbacks": "{disabled_callbacks()}",
            "data-menu-context-events": "{context_events()}",
            ContextMenu {
                open: open_read,
                on_open_change: move |next: bool| {
                    open_changes.set(open_changes() + 1);
                    open.set(next);
                },
                ContextMenuTrigger {
                    div {
                        id: "mounted-menu-trigger",
                        "data-menu-trigger": "true",
                        tabindex: "0",
                        oncontextmenu: move |_| context_events.set(context_events() + 1),
                        "Right-click for actions"
                    }
                }
                ContextMenuContent {
                    ContextMenuItem {
                        value: "copy",
                        index: 0usize,
                        on_select: move |value: String| {
                            selections.set(selections() + 1);
                            last_selection.set(value);
                            actions.set(actions() + 1);
                        },
                        "Copy"
                    }
                    ContextMenuItem {
                        value: "paste",
                        index: 1usize,
                        disabled: true,
                        on_select: move |_value: String| {
                            disabled_callbacks.set(disabled_callbacks() + 1);
                        },
                        "Paste (disabled)"
                    }
                    ContextMenuItem {
                        value: "delete",
                        index: 2usize,
                        on_select: move |value: String| {
                            selections.set(selections() + 1);
                            last_selection.set(value);
                            actions.set(actions() + 1);
                        },
                        "Delete"
                    }
                }
            }
            button {
                id: "mounted-menu-cleanup",
                onclick: move |_| props.on_cleanup.call(()),
                "Cleanup mounted menu fixture"
            }
        }
    }
}

fn flag(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}
