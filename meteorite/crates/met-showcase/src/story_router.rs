//! Routed per-story gallery and side-by-side comparison view.
//!
//! Each pane mounts the real production component through a named state preset
//! with its own signals, scoped theme variables and generated DOM identity.
//! Build facts come only from supplied verified manifest metadata.

use dioxus::prelude::*;
use met_core::Appearance;
use met_core::Theme;
use met_core::ThemeScope;

use crate::coverage::gallery_section_for;
use crate::coverage::COMPONENT_EXAMPLES;
use crate::rich_components::story_supported;
use crate::rich_components::StoryPreset;
use crate::stories::PaneSelection;
use crate::stories::PaneSide;
use crate::stories::PaneTheme;
use crate::stories::StoryBuildIdentity;
use crate::stories::StoryBuildIdentities;
use crate::stories::StoryRoute;
use crate::stories::STORIES;

#[component]
pub fn StoryRouteView(
    route: StoryRoute,
    identities: StoryBuildIdentities,
    /// Application-owned revision for the left pane. Changing it remounts only
    /// the left pane, so pane-local story state resets independently.
    #[props(default)]
    left_revision: u64,
    /// Application-owned revision for the right pane.
    #[props(default)]
    right_revision: u64,
) -> Element {
    match route {
        StoryRoute::Gallery => rsx! { StoryIndex { identity: identities.left } },
        StoryRoute::Story(pane) => rsx! {
            section {
                class: "met-story-route",
                "data-met-route": "story",
                "aria-label": "Story route",
                p { a { href: "?", "← All stories" } }
                StoryPane { pane, identity: identities.left, side: "single".to_string() }
            }
        },
        StoryRoute::Compare { left, right } => {
            let panes = [
                ("left", left, identities.pane_identity(PaneSide::Left).clone(), left_revision),
                ("right", right, identities.pane_identity(PaneSide::Right).clone(), right_revision),
            ];
            rsx! {
                section {
                    class: "met-story-route met-story-route--compare",
                    "data-met-route": "compare",
                    "aria-label": "Story comparison",
                    p { a { href: "?", "← All stories" } }
                    div {
                        class: "met-story-comparison",
                        style: "display: grid; gap: 12px; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));",
                        for (side, pane, identity, revision) in panes {
                            StoryPane {
                                key: "{side}-{revision}",
                                pane,
                                identity,
                                side: side.to_string(),
                            }
                        }
                    }
                }
            }
        },
        StoryRoute::Invalid { requested, reason } => rsx! {
            section {
                class: "met-story-route met-story-route--invalid",
                "data-met-route": "invalid",
                role: "alert",
                p { a { href: "?", "← All stories" } }
                h2 { "Story route not available" }
                p { "Requested: {requested}" }
                p { "{reason}" }
            }
        },
    }
}

/// Gallery index with direct links. This is the discoverable per-story route
/// surface; the full gallery remains the default when no route is supplied.
#[component]
pub fn StoryIndex(identity: StoryBuildIdentity) -> Element {
    rsx! {
        section {
            class: "met-story-index",
            "data-met-route": "index",
            "aria-label": "Component story index",
            header {
                h2 { "Component stories" }
                p {
                    "Direct links: "
                    code { "?story=code-viewer" }
                    " · comparison: "
                    code { "?compare=code-viewer@highlighted@390x844@light@reduced,log-view@error" }
                }
                BuildIdentityLine { identity: identity.clone() }
            }
            ul {
                for story in STORIES.iter() {
                    li { key: "{story.id}",
                        a { href: "?story={story.id}", "data-story-id": "{story.id}", "{story.title}" }
                        span { class: "met-story-index-states", " — states: {story.states.join(\", \")}" }
                    }
                }
            }
            h3 { "Full gallery component anchors" }
            p {
                "Every maintained component also has a section in the main gallery. "
                "Use these anchors when the component has no standalone story preset."
            }
            ul {
                for component in COMPONENT_EXAMPLES.iter() {
                    if let Some(section) = gallery_section_for(component) {
                        li { key: "{component}",
                            a {
                                href: "#met-section-{section}",
                                "data-component-anchor": "{component}",
                                "data-gallery-section": "{section}",
                                "{component}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn StoryPane(pane: PaneSelection, identity: StoryBuildIdentity, side: String) -> Element {
    let scope_class = format!("met-story-pane-{side}");
    let selector = format!(".{scope_class}");
    let theme = match pane.theme {
        PaneTheme::Dark => Theme::dark(),
        PaneTheme::Light => Theme::light(),
    };
    let reduced_motion = pane.motion == crate::stories::MotionPreference::Reduced;
    let supported = story_supported(&pane.story) && crate::stories::state_supported(&pane.story, &pane.state);
    let container_style = format!(
        "width: {}px; max-width: 100%; min-height: {}px; overflow: auto;",
        pane.width, pane.height
    );

    rsx! {
        ThemeScope {
            theme,
            selector,
            appearance: Appearance::Inherit,
            div {
                class: "met-story-pane {scope_class}",
                style: "{container_style}",
                "data-pane": "{side}",
                "data-story": "{pane.story}",
                "data-state": "{pane.state}",
                "data-viewport": "{pane.width}x{pane.height}",
                "data-pane-theme": "{pane.theme.label()}",
                "data-motion": "{pane.motion.label()}",
                header { class: "met-story-pane-header",
                    h3 { "{pane.story}@{pane.state}" }
                    p { {pane.settings_label()} }
                    BuildIdentityLine { identity }
                }
                if reduced_motion {
                    p { class: "met-story-pane-motion", role: "status", "Reduced motion requested" }
                }
                if supported {
                    StoryPreset { story: pane.story.clone(), state: pane.state.clone() }
                } else {
                    p { role: "alert", "No mounted preset for the selected story or state" }
                }
            }
        }
    }
}

#[component]
fn BuildIdentityLine(identity: StoryBuildIdentity) -> Element {
    if identity.verified() {
        rsx! {
            p {
                class: "met-build-identity",
                "data-build-verified": "true",
                "data-build-source": "{identity.source_sha256}",
                "data-build-command": "{identity.command_sha256}",
                "data-build-target": "{identity.target}",
                "Exact build: {identity.source_label()} · target {identity.target}"
            }
        }
    } else {
        rsx! {
            p {
                class: "met-build-identity met-build-identity--unverified",
                "data-build-verified": "false",
                role: "status",
                "Unverified build: no supplied manifest metadata"
            }
        }
    }
}
