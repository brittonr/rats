//! Mounted-browser fixture for side-by-side story comparison.
//!
//! The fixture mounts the production [`StoryRouteView`] in compare mode with
//! two independently supplied build manifests, caller-owned pane selections and
//! per-pane revisions. It exposes bounded facts for Chromium evidence and
//! performs no network, storage or downstream application work.

use dioxus::prelude::*;

use crate::stories::MotionPreference;
use crate::stories::PaneSelection;
use crate::stories::PaneTheme;
use crate::stories::StoryBuildIdentities;
use crate::stories::StoryRoute;
use crate::story_router::StoryRouteView;

const FIXTURE_ID: &str = "mounted-story-comparison.meteorite.v1";
const LEFT_MANIFEST: &str = r#"{
    "schema": "rats.browser-delivery-manifest.v1",
    "entrypoint": "met-showcase",
    "source_sha256": "1111111111111111111111111111111111111111111111111111111111111111",
    "command_sha256": "3333333333333333333333333333333333333333333333333333333333333333",
    "target": "meteorite.chromium-linux",
    "tools": {"rustc": "1.99.1", "dioxus_cli": "0.7.10"}
}"#;
const RIGHT_MANIFEST: &str = r#"{
    "schema": "rats.browser-delivery-manifest.v1",
    "entrypoint": "met-showcase",
    "source_sha256": "2222222222222222222222222222222222222222222222222222222222222222",
    "command_sha256": "4444444444444444444444444444444444444444444444444444444444444444",
    "target": "meteorite.wasm32-web",
    "tools": {"rustc": "1.99.1", "dioxus_cli": "0.7.10"}
}"#;
const STORY: &str = "code-viewer";

/// Mounts the story comparison fixture used by Chromium evidence.
#[component]
pub fn BrowserMountedStoryComparisonFixture() -> Element {
    let mut mounted = use_signal(|| true);
    let mut lifecycle = use_signal(|| "mounted");
    let mut mode = use_signal(|| "compare");
    let mut left_state = use_signal(|| "default");
    let mut right_state = use_signal(|| "default");
    let mut left_theme = use_signal(|| PaneTheme::Dark);
    let mut right_theme = use_signal(|| PaneTheme::Light);
    let mut left_width = use_signal(|| 960_u32);
    let mut left_revision = use_signal(|| 0_u64);
    let mut right_revision = use_signal(|| 0_u64);
    let mut invalid = use_signal(|| false);
    let mut right_unverified = use_signal(|| false);

    let identities = if right_unverified() {
        StoryBuildIdentities::from_manifests(Some(LEFT_MANIFEST), None)
    } else {
        StoryBuildIdentities::from_manifests(Some(LEFT_MANIFEST), Some(RIGHT_MANIFEST))
    };
    let route = if invalid() {
        StoryRoute::Invalid {
            requested: "?story=missing-story".to_string(),
            reason: "Unknown story missing-story".to_string(),
        }
    } else {
        let left = pane(
            STORY,
            &left_state(),
            left_theme(),
            left_width(),
            720,
            MotionPreference::Full,
        );
        let right = pane(
            STORY,
            &right_state(),
            right_theme(),
            960,
            720,
            MotionPreference::Reduced,
        );
        if mode() == "single" {
            StoryRoute::Story(left)
        } else {
            StoryRoute::Compare { left, right }
        }
    };

    rsx! {
        section {
            id: "mounted-story-comparison-runtime-fixture",
            "data-mounted-story-comparison-fixture": FIXTURE_ID,
            "data-mounted-story-comparison-ready": "true",
            "data-mounted-story-comparison-lifecycle": lifecycle(),
            "data-mounted-story-comparison-mode": mode(),
            "data-mounted-story-comparison-invalid": if invalid() { "true" } else { "false" },
            "data-mounted-story-comparison-right-unverified": if right_unverified() { "true" } else { "false" },

            h2 { "Mounted story comparison" }

            div { id: "mounted-story-comparison-controls", role: "group", "aria-label": "Story comparison fixtures",
                button {
                    id: "mounted-story-comparison-mode-single",
                    r#type: "button",
                    onclick: move |_| mode.set("single"),
                    "Single pane"
                }
                button {
                    id: "mounted-story-comparison-mode-compare",
                    r#type: "button",
                    onclick: move |_| mode.set("compare"),
                    "Two panes"
                }
                button {
                    id: "mounted-story-comparison-left-theme",
                    r#type: "button",
                    onclick: move |_| left_theme.set(toggle_theme(left_theme())),
                    "Toggle left theme"
                }
                button {
                    id: "mounted-story-comparison-right-theme",
                    r#type: "button",
                    onclick: move |_| right_theme.set(toggle_theme(right_theme())),
                    "Toggle right theme"
                }
                button {
                    id: "mounted-story-comparison-left-width",
                    r#type: "button",
                    onclick: move |_| left_width.set(if left_width() == 960 { 720 } else { 960 }),
                    "Toggle left width"
                }
                button {
                    id: "mounted-story-comparison-left-state",
                    r#type: "button",
                    onclick: move |_| {
                        left_state.set(if left_state() == "default" { "highlighted" } else { "default" });
                    },
                    "Toggle left state"
                }
                button {
                    id: "mounted-story-comparison-reset-left",
                    r#type: "button",
                    onclick: move |_| {
                        left_state.set("default");
                        left_revision += 1;
                    },
                    "Reset left pane"
                }
                button {
                    id: "mounted-story-comparison-reset-right",
                    r#type: "button",
                    onclick: move |_| {
                        right_state.set("default");
                        right_revision += 1;
                    },
                    "Reset right pane"
                }
                button {
                    id: "mounted-story-comparison-invalid",
                    r#type: "button",
                    onclick: move |_| invalid.set(true),
                    "Show invalid route"
                }
                button {
                    id: "mounted-story-comparison-unsupported",
                    r#type: "button",
                    onclick: move |_| {
                        mode.set("compare");
                        invalid.set(false);
                        left_state.set("unsupported-state");
                    },
                    "Show unsupported preset"
                }
                button {
                    id: "mounted-story-comparison-unverified",
                    r#type: "button",
                    onclick: move |_| right_unverified.set(true),
                    "Show unverified build"
                }
                button {
                    id: "mounted-story-comparison-restore",
                    r#type: "button",
                    onclick: move |_| {
                        invalid.set(false);
                        right_unverified.set(false);
                        left_state.set("default");
                        right_state.set("default");
                        mode.set("compare");
                    },
                    "Restore comparison"
                }
                button {
                    id: "mounted-story-comparison-cleanup",
                    r#type: "button",
                    onclick: move |_| {
                        mounted.set(false);
                        lifecycle.set("cleaned");
                    },
                    "Cleanup comparison fixture"
                }
            }

            if mounted() {
                div { id: "mounted-story-comparison-surface",
                    StoryRouteView {
                        route,
                        identities,
                        left_revision: left_revision(),
                        right_revision: right_revision(),
                    }
                }
            } else {
                output {
                    id: "mounted-story-comparison-cleanup-marker",
                    "data-mounted-story-comparison-cleanup": "pass",
                    "cleaned"
                }
                button {
                    id: "mounted-story-comparison-remount",
                    r#type: "button",
                    onclick: move |_| {
                        mounted.set(true);
                        lifecycle.set("remounted");
                    },
                    "Remount comparison fixture"
                }
            }
        }
    }
}

fn pane(
    story: &str,
    state: &str,
    theme: PaneTheme,
    width: u32,
    height: u32,
    motion: MotionPreference,
) -> PaneSelection {
    PaneSelection {
        story: story.to_string(),
        state: state.to_string(),
        width,
        height,
        theme,
        motion,
    }
}

fn toggle_theme(theme: PaneTheme) -> PaneTheme {
    match theme {
        PaneTheme::Dark => PaneTheme::Light,
        PaneTheme::Light => PaneTheme::Dark,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_manifests_are_verified_distinct_identities() {
        let identities = StoryBuildIdentities::from_manifests(Some(LEFT_MANIFEST), Some(RIGHT_MANIFEST));
        assert!(identities.left.verified());
        assert!(identities.right.verified());
        assert_ne!(identities.left.source_sha256, identities.right.source_sha256);
        assert_ne!(identities.left.command_sha256, identities.right.command_sha256);
        assert_ne!(identities.left.target, identities.right.target);
        let missing = StoryBuildIdentities::from_manifests(Some(LEFT_MANIFEST), None);
        assert!(missing.left.verified());
        assert!(!missing.right.verified());
    }

    #[test]
    fn pane_revisions_and_themes_are_independent_values() {
        assert_eq!(toggle_theme(PaneTheme::Dark), PaneTheme::Light);
        assert_eq!(toggle_theme(PaneTheme::Light), PaneTheme::Dark);
        let left = pane(STORY, "default", PaneTheme::Dark, 960, 720, MotionPreference::Full);
        let right = pane(STORY, "default", PaneTheme::Light, 960, 720, MotionPreference::Reduced);
        assert_ne!(left.theme, right.theme);
        assert_ne!(left.motion, right.motion);
    }
}
