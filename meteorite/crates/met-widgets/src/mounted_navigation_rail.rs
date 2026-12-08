//! Closed mounted-browser fixture for the production navigation rail.
//!
//! Two independent instances exercise compact, hover/focus expansion, accepted
//! pinning, rail/drawer switching and drawer focus restoration. Accepted
//! pin/drawer/layout state is caller-owned; the component only emits typed
//! intents, which the fixture records and applies as explicit application
//! policy.

use dioxus::prelude::*;
use met_layout::NavigationRail;
use met_layout::NavigationRailIntent;
use met_layout::NavigationRailItem;
use met_layout::NavigationRailLayout;

const FIXTURE_ID: &str = "mounted-navigation-rail.meteorite.v1";
const LONG_LABEL: &str =
    "Settings and organisation administration destination with a deliberately long label for wrapping evidence";
const NAV_FIXTURE_CSS: &str = r#"
.mounted-nav-fixture, .mounted-nav-fixture * { box-sizing: border-box; }
.mounted-nav-fixture { display: flex; flex-wrap: wrap; gap: 24px; align-items: flex-start; max-width: 100%; }
.mounted-nav-instance { border: 1px solid #9aa4b2; padding: 12px; max-width: 100%; overflow-wrap: anywhere; }
.mounted-nav-controls { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 12px; max-width: 340px; }
.mounted-nav-host { position: relative; }
.met-nav-rail { position: relative; display: flex; flex-direction: column; gap: 8px; width: 4rem; padding: 8px; border: 1px solid #6b7280; overflow: hidden; transition: width 120ms ease; }
.met-nav-rail--expanded, .met-nav-rail--pinned { width: 16rem; }
.met-nav-rail--drawer { position: fixed; left: 24px; top: 24px; z-index: 30; width: 16rem; background: #ffffff; box-shadow: 0 8px 30px rgba(0, 0, 0, 0.3); }
.met-nav-rail--compact .met-nav-rail-label { display: none; }
.met-nav-rail-drawer-backdrop { position: fixed; inset: 0; z-index: 20; background: rgba(17, 24, 39, 0.45); }
.met-nav-rail-items { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 4px; }
.met-nav-rail-item { display: flex; align-items: center; gap: 8px; padding: 6px; color: inherit; text-decoration: none; border: 1px solid transparent; white-space: normal; overflow-wrap: anywhere; }
.met-nav-rail-item:focus-visible { outline: 3px solid #2563eb; outline-offset: 2px; }
.met-nav-rail-item[aria-current="page"] { border-color: #2563eb; font-weight: 700; }
.met-nav-rail-icon { flex: 0 0 1.25rem; text-align: center; }
.met-nav-rail-pin, .met-nav-rail-close { min-height: 24px; }
.mounted-nav-outside-input { margin-top: 8px; }
@media (prefers-reduced-motion: reduce) { .met-nav-rail { transition: none !important; animation: none !important; } }
@media (max-width: 640px) { .mounted-nav-instance { width: 100%; } }
"#;

/// Mounts two production navigation rails for Chromium evidence.
#[component]
pub fn BrowserMountedNavigationRailFixture() -> Element {
    rsx! {
        style { "{NAV_FIXTURE_CSS}" }
        section {
            id: "mounted-navigation-rail-fixture",
            class: "mounted-nav-fixture",
            "data-mounted-navigation-rail": FIXTURE_ID,
            "data-navigation-rail-ready": "true",
            NavInstance { instance: "a".to_string(), initially_pinned: false }
            NavInstance { instance: "b".to_string(), initially_pinned: false }
        }
    }
}

#[component]
fn NavInstance(instance: String, #[props(default)] initially_pinned: bool) -> Element {
    let root_id = format!("mounted-nav-instance-{instance}");
    let mut pinned = use_signal(|| initially_pinned);
    let mut drawer_open = use_signal(|| false);
    let mut layout = use_signal(|| NavigationRailLayout::Rail);
    let mut accepted_route = use_signal(|| String::from("runs"));
    let mut intents = use_signal(|| 0_usize);
    let mut last_intent = use_signal(|| String::from("none"));
    let mut pin_requests = use_signal(|| 0_usize);
    let mut close_requests = use_signal(|| 0_usize);
    let current_route = accepted_route();
    let items = navigation_items(&current_route);
    let label = format!("Navigation {instance}");
    let is_drawer = layout() == NavigationRailLayout::Drawer;

    rsx! {
        div {
            id: "{root_id}",
            class: "mounted-nav-instance",
            "data-nav-instance": "{instance}",
            "data-nav-ready": "true",
            "data-nav-layout": if is_drawer { "drawer" } else { "rail" },
            "data-nav-pinned": if pinned() { "true" } else { "false" },
            "data-nav-open": if drawer_open() { "true" } else { "false" },
            "data-nav-current": "{current_route}",
            "data-nav-intents": intents(),
            "data-nav-last-intent": last_intent(),
            "data-nav-pin-requests": pin_requests(),
            "data-nav-close-requests": close_requests(),
            div { class: "mounted-nav-controls",
                button {
                    id: "nav-open-{instance}",
                    r#type: "button",
                    onclick: move |_| {
                        drawer_open.set(true);
                        layout.set(NavigationRailLayout::Drawer);
                    },
                    "Open drawer"
                }
                button {
                    id: "nav-narrow-{instance}",
                    r#type: "button",
                    onclick: move |_| {
                        layout.set(NavigationRailLayout::Drawer);
                        drawer_open.set(true);
                    },
                    "Narrow drawer"
                }
                button {
                    id: "nav-wide-{instance}",
                    r#type: "button",
                    onclick: move |_| {
                        drawer_open.set(false);
                        layout.set(NavigationRailLayout::Rail);
                    },
                    "Wide rail"
                }
                button {
                    id: "nav-pin-prop-on-{instance}",
                    r#type: "button",
                    onclick: move |_| pinned.set(true),
                    "Set pinned prop"
                }
                button {
                    id: "nav-pin-prop-off-{instance}",
                    r#type: "button",
                    onclick: move |_| pinned.set(false),
                    "Clear pinned prop"
                }
                button {
                    id: "nav-accept-workflows-{instance}",
                    r#type: "button",
                    onclick: move |_| accepted_route.set(String::from("workflows")),
                    "Accept workflows route"
                }
            }
            div { class: "mounted-nav-host",
                NavigationRail {
                    items,
                    layout: layout(),
                    pinned: pinned(),
                    drawer_open: drawer_open(),
                    label,
                    on_intent: move |intent| {
                        intents += 1;
                        match intent {
                            NavigationRailIntent::TogglePin { next } => {
                                pin_requests += 1;
                                last_intent.set(format!("toggle-pin:{next}"));
                                pinned.set(next);
                            }
                            NavigationRailIntent::OpenDrawer => {
                                last_intent.set(String::from("open-drawer"));
                                drawer_open.set(true);
                            }
                            NavigationRailIntent::CloseDrawer => {
                                close_requests += 1;
                                last_intent.set(String::from("close-drawer"));
                                drawer_open.set(false);
                            }
                        }
                    },
                }
            }
            input {
                class: "mounted-nav-outside-input",
                "aria-label": "Unrelated host input {instance}",
                placeholder: "host input"
            }
        }
    }
}

fn navigation_items(current_route: &str) -> Vec<NavigationRailItem> {
    [
        ("runs", "Runs", "#/runs"),
        ("workflows", "Workflows", "#/workflows"),
        ("sources", "Sources", "#/sources"),
        ("settings", LONG_LABEL, "#/settings"),
    ]
    .into_iter()
    .map(|(id, label, href)| {
        let item =
            NavigationRailItem::new(id, label, href).with_icon(rsx! { span { class: "mounted-nav-icon-glyph", "◈" } });
        if id == current_route { item.current() } else { item }
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use met_layout::NavigationRailVisual;
    use met_layout::navigation_rail_visual;

    #[test]
    fn fixture_routes_are_unique_real_links_with_one_current_page() {
        let items = navigation_items("workflows");
        let hrefs = items.iter().map(|item| item.href.as_str()).collect::<Vec<_>>();
        let mut unique = hrefs.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), items.len());
        assert_eq!(items.iter().filter(|item| item.current).count(), 1);
        assert!(items.iter().any(|item| item.label == LONG_LABEL));
    }

    #[test]
    fn closed_drawer_never_expands_and_presentations_keep_the_same_routes() {
        assert_eq!(
            navigation_rail_visual(NavigationRailLayout::Drawer, true, false, true),
            NavigationRailVisual::Compact,
            "a closed drawer does not become a hover-expanded rail"
        );
        let rail = navigation_items("workflows");
        let drawer = navigation_items("workflows");
        let ids = rail.iter().map(|item| item.id.as_str()).collect::<Vec<_>>();
        let drawer_ids = drawer.iter().map(|item| item.id.as_str()).collect::<Vec<_>>();
        assert_eq!(ids, drawer_ids, "rail and drawer presentations expose one link per identity");
        assert_eq!(rail.iter().filter(|item| item.current).count(), 1);
        assert_eq!(drawer.iter().filter(|item| item.current).count(), 1);
    }
}
