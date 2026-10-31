//! Focused mounted-browser tabs fixture over the production Meteorite adapter.
//!
//! This surface is intentionally tabs-only. It exposes stable fixture IDs for
//! direct browser evidence and does not provide arbitrary DOM queries or a
//! reusable automation API.

use dioxus::prelude::*;
use ratcore::headless_components::TabDescriptor;
use ratcore::headless_components::TabId;
use ratcore::headless_components::TabPanelDescriptor;
use ratcore::headless_components::TabPanelId;
use ratcore::headless_components::TabSlotId;
use ratcore::headless_components::TabsActivationPolicy;
use ratcore::headless_components::TabsCatalog;
use ratcore::headless_components::TabsIntent;
use ratcore::headless_components::TabsOrientation;
use ratcore::headless_components::TabsTransition;
use ratcore::headless_components::TabsTransitionEvent;

use crate::MeteoriteTabKey;
use crate::MeteoriteTabsAdapter;

const FIXTURE_ID: &str = "mounted-tabs.meteorite.v1";
const OVERVIEW_ID: &str = "tab.overview";
const DETAILS_ID: &str = "tab.details";
const HISTORY_ID: &str = "tab.history";
const MAX_TRANSITION_MARKERS: usize = 32;

/// Mounts the closed production-adapter tabs fixture used by Chromium evidence.
#[component]
pub fn BrowserMountedTabsFixture() -> Element {
    let mut mounted = use_signal(|| true);
    let mut lifecycle = use_signal(|| "mounted");
    rsx! {
        section {
            id: "mounted-tabs-runtime-fixture",
            "data-mounted-tabs-fixture": FIXTURE_ID,
            "data-mounted-tabs-ready": "true",
            "data-mounted-tabs-lifecycle": lifecycle(),
            if mounted() {
                MountedTabsInner {
                    on_cleanup: move |_| {
                        mounted.set(false);
                        lifecycle.set("cleaned");
                    }
                }
            } else {
                output {
                    id: "mounted-tabs-cleanup-marker",
                    "data-mounted-tabs-cleanup": "pass",
                    "cleaned"
                }
                button {
                    id: "mounted-tabs-remount",
                    onclick: move |_| {
                        mounted.set(true);
                        lifecycle.set("remounted");
                    },
                    "Remount tabs fixture"
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct MountedTabsInnerProps {
    on_cleanup: EventHandler<()>,
}

#[component]
fn MountedTabsInner(props: MountedTabsInnerProps) -> Element {
    let mut adapter = use_signal(|| fixture_adapter().expect("checked mounted tabs fixture"));
    let mut transition_markers = use_signal(Vec::<&'static str>::new);
    let projection = adapter.read().projection();
    let selected = projection.tabs.iter().find(|tab| tab.is_selected()).map_or("none", |tab| tab.id.as_str());
    let focused = projection.tabs.iter().find(|tab| tab.is_focused()).map_or("none", |tab| tab.id.as_str());
    let semantic_hash = ratcore::focus::semantic_snapshot_hash(&projection.semantics);
    let markers = transition_markers().join(",");

    rsx! {
        div {
            id: "mounted-tabs-production-path",
            role: "tablist",
            aria_orientation: projection.list.orientation.as_str(),
            "data-mounted-tabs-generation": "{projection.generation}",
            "data-mounted-tabs-selected": selected,
            "data-mounted-tabs-focused": focused,
            "data-mounted-tabs-semantic-hash": semantic_hash,
            "data-mounted-tabs-transitions": markers,
            for tab in projection.tabs.iter().filter(|tab| !tab.is_hidden()) {
                button {
                    key: "{tab.id}",
                    id: "mounted-tabs-trigger-{tab.id}",
                    role: "tab",
                    "data-mounted-tab-id": tab.id.as_str(),
                    "data-mounted-semantic-id": tab.id.as_str(),
                    aria_selected: tab.is_selected(),
                    aria_controls: "mounted-tabs-panel-{tab.panel_id}",
                    tabindex: if tab.is_focused() { "0" } else { "-1" },
                    disabled: tab.is_disabled(),
                    onkeydown: {
                        let tab_id = tab.id.clone();
                        move |event: KeyboardEvent| {
                            let Some(key) = browser_key(&event.key()) else {
                                return;
                            };
                            event.prevent_default();
                            let focus = {
                                let mut value = adapter.write();
                                let Some(transition) = value.handle_key(key) else {
                                    append_marker(&mut transition_markers, "rejected");
                                    return;
                                };
                                apply_caller_commit(&mut value, transition, &mut transition_markers);
                                value.projection().tabs.into_iter().find(|candidate| candidate.is_focused()).map(|candidate| candidate.id)
                            };
                            if let Some(focus) = focus {
                                focus_browser_trigger(&focus);
                            } else {
                                focus_browser_trigger(&tab_id);
                            }
                        }
                    },
                    onclick: {
                        let tab_id = tab.id.clone();
                        move |_| {
                            let mut value = adapter.write();
                            let transition = value.handle_primary_pointer(tab_id.clone());
                            apply_caller_commit(&mut value, transition, &mut transition_markers);
                            drop(value);
                            focus_browser_trigger(&tab_id);
                        }
                    },
                    "{tab.label}"
                }
            }
        }
        for panel in projection.panels.iter().filter(|panel| panel.is_active) {
            div {
                id: "mounted-tabs-panel-{panel.id}",
                role: "tabpanel",
                aria_labelledby: "mounted-tabs-trigger-{panel.tab_id}",
                "data-mounted-panel-id": panel.id.as_str(),
                "Panel for {panel.tab_id}"
            }
        }
        button {
            id: "mounted-tabs-cleanup",
            onclick: move |_| props.on_cleanup.call(()),
            "Cleanup mounted tabs fixture"
        }
    }
}

fn fixture_adapter() -> Result<MeteoriteTabsAdapter, Vec<ratcore::headless_components::TabsDiagnostic>> {
    MeteoriteTabsAdapter::new(
        fixture_catalog(),
        TabId::new(OVERVIEW_ID),
        TabId::new(OVERVIEW_ID),
        TabsOrientation::Horizontal,
        TabsActivationPolicy::Manual,
    )
}

fn fixture_catalog() -> TabsCatalog {
    let rows = [
        (OVERVIEW_ID, "Overview", false, false),
        ("tab.disabled", "Disabled", true, false),
        ("tab.hidden", "Hidden", false, true),
        (DETAILS_ID, "Details", false, false),
        (HISTORY_ID, "History", false, false),
    ];
    TabsCatalog {
        tabs: rows
            .iter()
            .map(|(id, label, disabled, hidden)| TabDescriptor {
                id: TabId::new(*id),
                panel_id: TabPanelId::new(id.replacen("tab.", "panel.", 1)),
                label: (*label).to_string(),
                is_disabled: *disabled,
                is_hidden: *hidden,
            })
            .collect(),
        panels: rows
            .iter()
            .map(|(id, _, _, _)| TabPanelDescriptor {
                id: TabPanelId::new(id.replacen("tab.", "panel.", 1)),
                slot_id: TabSlotId::new(id.replacen("tab.", "slot.", 1)),
            })
            .collect(),
    }
}

fn apply_caller_commit(
    adapter: &mut MeteoriteTabsAdapter,
    transition: TabsTransition,
    markers: &mut Signal<Vec<&'static str>>,
) {
    append_transition(markers, &transition);
    for intent in transition.intents {
        let TabsIntent::SelectionProposed { tab_id, .. } = intent;
        let committed = adapter.commit_selection(tab_id);
        append_transition(markers, &committed);
    }
}

fn append_transition(markers: &mut Signal<Vec<&'static str>>, transition: &TabsTransition) {
    if transition.events.is_empty() && !transition.diagnostics.is_empty() {
        append_marker(markers, "rejected");
    }
    for event in &transition.events {
        append_marker(markers, match event {
            TabsTransitionEvent::FocusChanged(_) => "focus-changed",
            TabsTransitionEvent::SelectionProposed(_) => "selection-proposed",
            TabsTransitionEvent::SelectionCommitted(_) => "selection-committed",
            TabsTransitionEvent::CatalogReplaced => "catalog-replaced",
            TabsTransitionEvent::OrientationChanged(_) => "orientation-changed",
            TabsTransitionEvent::ActivationPolicyChanged(_) => "activation-policy-changed",
        });
    }
}

fn append_marker(markers: &mut Signal<Vec<&'static str>>, marker: &'static str) {
    let mut values = markers.write();
    if values.len() < MAX_TRANSITION_MARKERS {
        values.push(marker);
    }
}

pub(crate) fn browser_key(key: &Key) -> Option<MeteoriteTabKey> {
    match key {
        Key::ArrowLeft => Some(MeteoriteTabKey::ArrowLeft),
        Key::ArrowRight => Some(MeteoriteTabKey::ArrowRight),
        Key::ArrowUp => Some(MeteoriteTabKey::ArrowUp),
        Key::ArrowDown => Some(MeteoriteTabKey::ArrowDown),
        Key::Home => Some(MeteoriteTabKey::Home),
        Key::End => Some(MeteoriteTabKey::End),
        Key::Enter => Some(MeteoriteTabKey::Enter),
        Key::Character(value) if value == " " => Some(MeteoriteTabKey::Space),
        _ => None,
    }
}

#[cfg(target_arch = "wasm32")]
fn focus_browser_trigger(id: &TabId) {
    use wasm_bindgen::JsCast as _;

    let element_id = format!("mounted-tabs-trigger-{id}");
    let _ = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(&element_id))
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
        .and_then(|element| element.focus().ok());
}

#[cfg(not(target_arch = "wasm32"))]
fn focus_browser_trigger(_id: &TabId) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_uses_production_adapter_and_skips_disabled_hidden_tabs() {
        let mut adapter = fixture_adapter().unwrap();
        let transition = adapter.handle_key(MeteoriteTabKey::ArrowRight).unwrap();
        assert!(matches!(
            transition.events.as_slice(),
            [TabsTransitionEvent::FocusChanged(id)] if id.as_str() == DETAILS_ID
        ));
        assert_eq!(adapter.projection().tabs.iter().filter(|tab| !tab.is_hidden()).count(), 4);
        assert!(adapter.projection().tabs[0].is_selected());
    }

    #[test]
    fn caller_commit_is_the_only_selection_mutation() {
        let mut adapter = fixture_adapter().unwrap();
        let moved = adapter.handle_key(MeteoriteTabKey::ArrowRight).unwrap();
        assert!(moved.intents.is_empty());
        assert!(adapter.projection().tabs[0].is_selected());
        let activated = adapter.handle_key(MeteoriteTabKey::Enter).unwrap();
        let TabsIntent::SelectionProposed { tab_id, .. } = activated.intents[0].clone();
        let committed = adapter.commit_selection(tab_id);
        assert!(matches!(committed.events.as_slice(), [TabsTransitionEvent::SelectionCommitted(_)]));
        assert!(adapter.projection().tabs[3].is_selected());
    }
}
