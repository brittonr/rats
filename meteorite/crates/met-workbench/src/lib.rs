//! Meteorite DOM shell and split-screen portal for the Rats Workbench.
//!
//! The portal host owns the only [`PortalHost`] (one `Session`). The left pane
//! renders DOM projections; the right pane is an embedded Ratzilla terminal
//! that reads a projection cell updated by the same host.

#![deny(missing_docs)]

pub mod portal;
pub mod surface;

use dioxus::prelude::*;
pub use portal::PortalHost;

/// Root Workbench DOM application.
#[component]
pub fn app() -> Element {
    let mut host = use_signal(PortalHost::new);
    let mut import_text = use_signal(String::new);
    let mut exported = use_signal(String::new);
    let view = host.read().view();
    let position = host.read().position();
    let length = host.read().len();
    let live = host.read().is_live();
    let mode = if live {
        "live".to_string()
    } else {
        format!("scrubbed:{position}")
    };
    let tree_selected = view
        .tree
        .selected
        .map_or_else(|| "none".to_string(), |node| node.to_string());
    let table_selected = view
        .table
        .selected
        .map_or_else(|| "none".to_string(), |id| id.to_string());

    #[cfg(target_arch = "wasm32")]
    embedded::use_mount(host);

    let tree_rows = view
        .tree
        .rows
        .iter()
        .map(|row| {
            let indent = "  ".repeat(row.depth);
            let marker = if row.has_children {
                if row.expanded { "v " } else { "> " }
            } else {
                "  "
            };
            let selected = if row.selected { " *" } else { "" };
            rsx! {
                div {
                    key: "{row.node}",
                    "data-workbench-tree-node": "{row.node}",
                    "data-workbench-tree-selected": if row.selected { "true" } else { "false" },
                    "{indent}{marker}{row.label}{selected}"
                }
            }
        })
        .collect::<Vec<_>>();
    let record_rows = view
        .table
        .rows
        .iter()
        .map(|row| {
            let selected = if row.selected { " *" } else { "" };
            rsx! {
                div {
                    key: "{row.id}",
                    "data-workbench-record": "{row.id}",
                    "data-workbench-record-selected": if row.selected { "true" } else { "false" },
                    "{row.id}  {row.title}  [{row.status.label()}]{selected}"
                }
            }
        })
        .collect::<Vec<_>>();
    let palette_rows = view
        .palette
        .rows
        .iter()
        .map(|row| {
            let marker = if row.active { "> " } else { "  " };
            rsx! {
                div {
                    "data-workbench-palette-row": "{row.action}",
                    "{marker}{row.label}"
                }
            }
        })
        .collect::<Vec<_>>();
    let dialog_rows = view
        .dialog
        .controls
        .iter()
        .map(|control| {
            let marker = if control.focused { "> " } else { "  " };
            rsx! {
                div {
                    "data-workbench-dialog-control": "{control.id}",
                    "{marker}{control.label}"
                }
            }
        })
        .collect::<Vec<_>>();

    rsx! {
        div {
            "data-workbench-host": "true",
            "data-workbench-revision": "{view.revision}",
            "data-workbench-tree-selected": "{tree_selected}",
            "data-workbench-table-selected": "{table_selected}",
            "data-workbench-log-position": "{position}",
            "data-workbench-log-length": "{length}",
            "data-workbench-mode": "{mode}",
            style: "font-family: ui-monospace, monospace; padding: 12px;",
            h1 { "Rats Workbench Portal" }
            p {
                "data-workbench-status": "true",
                "theme={view.theme.id.label()} focus={view.focus.label()} state={view.status}"
            }
            div {
                style: "display: flex; gap: 16px; align-items: stretch;",
                div {
                    "data-workbench-dom-pane": "true",
                    "data-workbench-key-owner": "dom-pane",
                    tabindex: "0",
                    style: "flex: 1; display: flex; gap: 12px;",
                    onkeydown: move |event: KeyboardEvent| {
                        if let Some(input) = portal::normalize_key(&event.key(), event.modifiers()) {
                            host.write().dispatch(input);
                        }
                    },
                    div {
                        style: "min-width: 220px;",
                        h2 { "Navigator" }
                        {tree_rows.into_iter()}
                    }
                    div {
                        style: "flex: 1;",
                        h2 { "Records" }
                        div { style: "display: flex; gap: 12px;",
                            div { style: "flex: 1;",
                                {record_rows.into_iter()}
                            }
                            div {
                                style: "min-width: 160px;",
                                h3 { "Query" }
                                p { "{view.query.text} ({view.query.match_count} matches)" }
                                h3 { "Layout" }
                                p { "{view.dock.orientation.label()} {view.dock.split_percent}%" }
                                h3 { "Pending" }
                                p { "{view.pending.len()}" }
                            }
                        }
                    }
                }
                div {
                    style: "flex: 1; display: flex; flex-direction: column;",
                    h2 { "Embedded Ratzilla" }
                    div {
                        id: portal::EMBEDDED_HOST_ID,
                        "data-workbench-embedded": "true",
                        "data-workbench-embedded-tree": "{tree_selected}",
                        style: "width: 720px; height: 420px; border: 1px solid #555; padding: 4px;",
                    }
                }
            }
            if view.palette.open {
                section {
                    "data-workbench-palette": "true",
                    h2 { "Palette · {view.palette.query}" }
                    {palette_rows.into_iter()}
                }
            }
            if view.dialog.open {
                section {
                    "data-workbench-dialog": "true",
                    h2 { "{view.dialog.title}" }
                    {dialog_rows.into_iter()}
                }
            }
            section {
                "data-workbench-time-travel": "true",
                h2 { "Time travel" }
                button {
                    onclick: move |_| {
                        let position = host.read().position();
                        host.write().scrub_to(position.saturating_sub(1));
                    },
                    "Step back"
                }
                button {
                    onclick: move |_| {
                        let position = host.read().position();
                        let length = host.read().len();
                        host.write().scrub_to((position + 1).min(length));
                    },
                    "Step forward"
                }
                button {
                    onclick: move |_| {
                        host.write().return_to_live();
                    },
                    "Return to live"
                }
                button {
                    onclick: move |_| {
                        host.write().branch_here();
                    },
                    "Branch here"
                }
                button {
                    onclick: move |_| {
                        exported.set(match host.read().export() {
                            Ok(fixture) => fixture,
                            Err(error) => format!("export failed: {error}"),
                        });
                    },
                    "Export fixture"
                }
                textarea {
                    value: "{import_text}",
                    oninput: move |event| import_text.set(event.value()),
                    rows: "4",
                    cols: "60",
                }
                button {
                    onclick: move |_| {
                        let text = import_text.read().clone();
                        let _ = host.write().import(&text);
                    },
                    "Import fixture"
                }
                pre {
                    "data-workbench-export": "true",
                    "{exported}"
                }
            }
        }
    }
}

/// Returns the record identities distilled from the embedded pane projection.
#[must_use]
pub fn pane_rows(host: &PortalHost) -> Vec<String> {
    portal::pane_record_rows(host)
}

#[cfg(target_arch = "wasm32")]
mod embedded {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::prelude::*;
    use rats_workbench::message::SurfaceInput;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;

    use crate::portal::{EMBEDDED_HOST_ID, PortalHost};

    /// Delay before the terminal measures its host.
    ///
    /// The vendored Ratzilla backend keeps the grid allocation and the terminal
    /// buffer in lockstep, so mounting before the layout settles no longer
    /// overruns the allocated cells (see `vendor/ratzilla/PATCH.md`). The mount
    /// still waits one beat for Dioxus to apply the page styles, because the
    /// backend measures the host on mount and window resize only.
    const MOUNT_DELAY_MILLIS: i32 = 100;

    /// Mounts the display-only Ratzilla pane over the host-owned model.
    pub fn use_mount(mut host: Signal<PortalHost>) {
        let projection = use_hook(|| host.read().pane_projection());
        let callback: Rc<RefCell<Option<Box<dyn FnMut(SurfaceInput)>>>> =
            use_hook(|| Rc::new(RefCell::new(None)));
        let mounted = use_hook(|| Rc::new(std::cell::Cell::new(false)));
        let input_callback = Rc::clone(&callback);
        if callback.borrow().is_none() {
            *callback.borrow_mut() = Some(Box::new(move |input| {
                host.write().dispatch(input);
            }));
        }
        use_effect(move || {
            if mounted.get() {
                return;
            }
            mounted.set(true);
            if let Some(document) = web_sys::window().and_then(|window| window.document()) {
                let mounts = document
                    .body()
                    .and_then(|body| body.get_attribute("data-workbench-mounts"))
                    .and_then(|value| value.parse::<u32>().ok())
                    .unwrap_or(0);
                if let Some(body) = document.body() {
                    let _ = body.set_attribute("data-workbench-mounts", &(mounts + 1).to_string());
                }
            }
            let mount_projection = Rc::clone(&projection);
            let mount_input = Rc::clone(&input_callback);
            let mount = Closure::once_into_js(move || {
                let _ = rat_workbench::web::mount_external(
                    EMBEDDED_HOST_ID,
                    mount_projection,
                    mount_input,
                );
            });
            if let Some(window) = web_sys::window() {
                let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                    mount.unchecked_ref::<js_sys::Function>(),
                    MOUNT_DELAY_MILLIS,
                );
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rats_workbench::message::{SurfaceInput, SurfaceKey, SurfaceKeyCode};

    #[test]
    fn dom_and_embedded_panes_share_one_projection() {
        let mut host = PortalHost::new();
        let _ = host.dispatch(SurfaceInput::Key(SurfaceKey::plain(SurfaceKeyCode::Tab)));
        let _ = host.dispatch(SurfaceInput::Key(SurfaceKey::plain(SurfaceKeyCode::Down)));
        let view = host.view();
        assert_eq!(pane_rows(&host), portal::pane_record_rows(&host));
        assert_eq!(
            portal::embedded_tree_rows(&host),
            portal::dom_tree_rows(&host)
        );
        assert_eq!(
            host.pane_projection().borrow().tree.selected,
            view.tree.selected
        );
    }
}
