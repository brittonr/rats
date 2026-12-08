//! Focused mounted-browser modal-dialog fixture over the production Meteorite dialog.
//!
//! This surface is intentionally modal-dialog-only. It exposes stable fixture
//! ids and bounded counters for direct browser evidence; it provides no
//! arbitrary DOM query, selector language, or reusable automation API.

use dioxus::prelude::*;

use crate::dialog::Dialog;
use crate::dialog::DialogContent;
use crate::dialog::DialogDescription;
use crate::dialog::DialogDismiss;
use crate::dialog::DialogTitle;

const FIXTURE_ID: &str = "mounted-modal.meteorite.v1";

/// Mounts the closed production-dialog fixture used by Chromium evidence.
#[component]
pub fn BrowserMountedModalFixture() -> Element {
    let mut primary_open = use_signal(|| false);
    let mut secondary_open = use_signal(|| false);
    let mut primary_closes = use_signal(|| 0_u32);
    let mut secondary_closes = use_signal(|| 0_u32);
    let mut primary_actions = use_signal(|| 0_u32);
    let mut secondary_actions = use_signal(|| 0_u32);
    let mut dismiss_count = use_signal(|| 0_u32);
    let mut background_keys = use_signal(|| 0_u32);
    let mut background_clicks = use_signal(|| 0_u32);
    let mut field_value = use_signal(String::new);

    rsx! {
        section {
            id: "mounted-modal-runtime-fixture",
            "data-mounted-modal-fixture": FIXTURE_ID,
            "data-mounted-modal-ready": "true",
            "data-modal-primary-open": flag(primary_open()),
            "data-modal-secondary-open": flag(secondary_open()),
            "data-modal-primary-closes": "{primary_closes()}",
            "data-modal-secondary-closes": "{secondary_closes()}",
            "data-modal-primary-actions": "{primary_actions()}",
            "data-modal-secondary-actions": "{secondary_actions()}",
            "data-modal-dismiss-count": "{dismiss_count()}",
            "data-modal-background-keys": "{background_keys()}",
            "data-modal-background-clicks": "{background_clicks()}",
            "data-modal-field-value": "{field_value()}",
            div {
                "data-modal-background": "true",
                onkeydown: move |_| background_keys.set(background_keys() + 1),
                button {
                    id: "mounted-modal-primary-invoker",
                    "data-modal-invoker": "primary",
                    onclick: move |_| primary_open.set(true),
                    "Open primary dialog"
                }
                button {
                    id: "mounted-modal-secondary-invoker",
                    "data-modal-invoker": "secondary",
                    onclick: move |_| secondary_open.set(true),
                    "Open secondary dialog"
                }
                button {
                    id: "mounted-modal-background",
                    "data-modal-background-button": "true",
                    onclick: move |_| background_clicks.set(background_clicks() + 1),
                    "Background action"
                }
            }
            Dialog {
                id: "mounted-modal-primary",
                open: primary_open(),
                on_open_change: move |open: bool| {
                    if !open {
                        primary_closes.set(primary_closes() + 1);
                        primary_open.set(false);
                    }
                },
                DialogContent {
                    DialogTitle { "Primary dialog" }
                    DialogDescription { "Primary dialog description." }
                    input {
                        id: "mounted-modal-primary-field",
                        "data-modal-control": "primary-field",
                        value: field_value(),
                        oninput: move |event| field_value.set(event.value()),
                    }
                    button {
                        "data-modal-control": "primary-confirm",
                        onclick: move |_| {
                            primary_actions.set(primary_actions() + 1);
                            primary_open.set(false);
                        },
                        "Confirm primary"
                    }
                    button {
                        "data-modal-control": "primary-cancel",
                        onclick: move |_| primary_open.set(false),
                        "Cancel primary"
                    }
                    DialogDismiss {
                        testid: "mounted-modal-primary-dismiss",
                        on_dismiss: move |_| dismiss_count.set(dismiss_count() + 1),
                        "x"
                    }
                }
            }
            Dialog {
                id: "mounted-modal-secondary",
                open: secondary_open(),
                on_open_change: move |open: bool| {
                    if !open {
                        secondary_closes.set(secondary_closes() + 1);
                        secondary_open.set(false);
                    }
                },
                DialogContent {
                    DialogTitle { "Secondary dialog" }
                    DialogDescription { "Secondary dialog description." }
                    button {
                        "data-modal-control": "secondary-confirm",
                        onclick: move |_| {
                            secondary_actions.set(secondary_actions() + 1);
                            secondary_open.set(false);
                        },
                        "Confirm secondary"
                    }
                    button {
                        "data-modal-control": "secondary-cancel",
                        onclick: move |_| secondary_open.set(false),
                        "Cancel secondary"
                    }
                    DialogDismiss {
                        testid: "mounted-modal-secondary-dismiss",
                        on_dismiss: move |_| dismiss_count.set(dismiss_count() + 1),
                        "x"
                    }
                }
            }
        }
    }
}

fn flag(open: bool) -> &'static str {
    if open { "true" } else { "false" }
}
