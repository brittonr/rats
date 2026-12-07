//! Default-off on-twos motion stories.
//!
//! Every story mounts the reducer-resolved plan for one component and one
//! state. The reducer owns treatment, budgets, poses and sampling; the story
//! only paints the supplied poses. No timer, clock or renderer effect lives
//! here, and the default state mounts no pose track at all.

use dioxus::prelude::*;
use ratcore::motion_twos::MotionComponent;
use ratcore::motion_twos::MotionPlan;
use ratcore::motion_twos::MotionTreatment;
use ratcore::motion_twos::PoseSample;
use ratcore::motion_twos::PoseTrack;
use ratcore::motion_twos::pose_started_ms;

/// Components that must have an opt-in story.
#[cfg(test)]
pub const REQUIRED_STORY_COMPONENTS: [MotionComponent; 8] = [
    MotionComponent::Dialog,
    MotionComponent::Popover,
    MotionComponent::Menu,
    MotionComponent::Tooltip,
    MotionComponent::Tabs,
    MotionComponent::Accordion,
    MotionComponent::Toast,
    MotionComponent::Slider,
];

/// Every component with a declared budget, including the switch table row.
pub const BUDGET_COMPONENTS: [MotionComponent; 9] = [
    MotionComponent::Dialog,
    MotionComponent::Popover,
    MotionComponent::Menu,
    MotionComponent::Tooltip,
    MotionComponent::Switch,
    MotionComponent::Tabs,
    MotionComponent::Accordion,
    MotionComponent::Slider,
    MotionComponent::Toast,
];

/// Story states exposed by every motion story.
pub const STORY_STATES: &[&str] = &["default", "on-twos", "reduced"];

/// One story's mounted treatment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionStoryState {
    /// Default off: host styling, no pose clock.
    HostDefault,
    /// Explicit opt-in: the declared 12-pose-per-second clocks.
    OnTwos,
    /// Reduced motion: one settled drawing per direction.
    Reduced,
}

impl MotionStoryState {
    /// Stable state label used by the gallery route.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::HostDefault => "default",
            Self::OnTwos => "on-twos",
            Self::Reduced => "reduced",
        }
    }

    /// Parses a routed state name.
    #[must_use]
    pub fn from_story_state(state: &str) -> Option<Self> {
        match state {
            "default" | "host-default" => Some(Self::HostDefault),
            "on-twos" => Some(Self::OnTwos),
            "reduced" => Some(Self::Reduced),
            _ => None,
        }
    }

    const fn flags(self) -> (bool, bool) {
        match self {
            Self::HostDefault => (false, false),
            Self::OnTwos => (true, false),
            Self::Reduced => (true, true),
        }
    }
}

/// Parses a story id such as `motion-dialog` into its component.
#[must_use]
pub fn component_from_story(story: &str) -> Option<MotionComponent> {
    story.strip_prefix("motion-").and_then(component_from_label)
}

/// Parses a component label into its declared component.
#[must_use]
pub fn component_from_label(label: &str) -> Option<MotionComponent> {
    match label {
        "dialog" => Some(MotionComponent::Dialog),
        "popover" => Some(MotionComponent::Popover),
        "menu" => Some(MotionComponent::Menu),
        "tooltip" => Some(MotionComponent::Tooltip),
        "switch" => Some(MotionComponent::Switch),
        "tabs" => Some(MotionComponent::Tabs),
        "accordion" => Some(MotionComponent::Accordion),
        "slider" => Some(MotionComponent::Slider),
        "toast" => Some(MotionComponent::Toast),
        _ => None,
    }
}

/// Resolves the mounted plan for one component and story state.
#[must_use]
pub fn resolve_for_state(component: MotionComponent, state: MotionStoryState) -> MotionPlan {
    let (requested, reduced_motion) = state.flags();
    MotionPlan::resolve(component, requested, reduced_motion)
}

/// Checked fixture identity for one story mount.
///
/// The identity records the resolved treatment and the actually held track,
/// not the declared budget, so a story cannot claim a pose it did not mount.
#[must_use]
pub fn fixture_identity(component: MotionComponent, state: MotionStoryState) -> String {
    let plan = resolve_for_state(component, state);
    format!(
        "{}|{}|treatment={}|enter={}|exit={}|enter_ms={}|exit_ms={}|item_ms={}|pointer_every_frame={}|no_opacity_fades={}",
        component.label(),
        state.label(),
        plan.treatment.label(),
        plan.enter.len(),
        plan.exit.len(),
        plan.enter.duration_ms(),
        plan.exit.duration_ms(),
        plan.item_stagger_ms(),
        yes_no(plan.pointer_tracks_every_frame()),
        yes_no(component.forbids_opacity_fades()),
    )
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

fn samples(track: &PoseTrack) -> Vec<PoseSample> {
    let count = u32::try_from(track.len()).unwrap_or(u32::MAX);
    (0..count).filter_map(|index| track.sample(pose_started_ms(index))).collect()
}

fn story_state_for_plan(plan: &MotionPlan) -> MotionStoryState {
    match plan.treatment {
        MotionTreatment::HostDefault => MotionStoryState::HostDefault,
        MotionTreatment::OnTwos => MotionStoryState::OnTwos,
        MotionTreatment::Instant => MotionStoryState::Reduced,
    }
}

fn scale_css(permille: u16) -> String {
    format!("{}.{:03}", permille / 1_000, permille % 1_000)
}

fn pose_style(sample: &PoseSample) -> String {
    format!(
        "transform: scale({}) translate({}px, {}px);",
        scale_css(sample.pose.scale_permille),
        sample.pose.translate_x_px,
        sample.pose.translate_y_px
    )
}

fn sample_rows(samples: &[PoseSample]) -> Vec<(String, String, String)> {
    samples
        .iter()
        .map(|sample| {
            (
                format!("#{}", sample.index),
                format!("{} ms · hold {} ms", sample.started_ms, sample.hold_ms),
                pose_style(sample),
            )
        })
        .collect()
}

/// Gallery section proving the default-off table and per-state isolation.
#[component]
pub fn Demo() -> Element {
    let mut on_twos = use_signal(|| false);
    let mut reduced = use_signal(|| false);
    let requested = on_twos();
    let reduce = reduced();
    let rows = BUDGET_COMPONENTS
        .iter()
        .map(|component| {
            let plan = MotionPlan::resolve(*component, requested, reduce);
            let enter = sample_rows(&samples(&plan.enter));
            let exit = sample_rows(&samples(&plan.exit));
            let enter_poses = enter.len();
            let exit_poses = exit.len();
            let identity = fixture_identity(*component, story_state_for_plan(&plan));
            (*component, plan, enter, enter_poses, exit, exit_poses, identity)
        })
        .collect::<Vec<_>>();

    rsx! {
        div { "data-met-showcase-component": "motion-twos",
            p {
                role: "status",
                "Motion on twos is default off. Pointer positions stay smooth; reduced motion jumps to the settled pose."
            }
            div { role: "group", "aria-label": "Motion treatment",
                button {
                    r#type: "button",
                    class: "met-button",
                    "data-motion-toggle": "on-twos",
                    "aria-pressed": if requested { "true" } else { "false" },
                    onclick: move |_| on_twos.set(!requested),
                    "On twos"
                }
                button {
                    r#type: "button",
                    class: "met-button",
                    "data-motion-toggle": "reduced",
                    "aria-pressed": if reduce { "true" } else { "false" },
                    onclick: move |_| reduced.set(!reduce),
                    "Reduced motion"
                }
            }
            table { class: "met-motion-budgets",
                caption { "Declared pose budgets" }
                thead {
                    tr {
                        th { "Component" }
                        th { "Enter poses" }
                        th { "Exit poses" }
                        th { "Enter duration" }
                        th { "Exit duration" }
                        th { "Item stagger" }
                        th { "Pointer every frame" }
                        th { "No opacity fades" }
                    }
                }
                tbody {
                    for (component, plan, _enter, _enter_poses, _exit, _exit_poses, _identity) in rows.iter() {
                        tr {
                            "data-motion-component": "{component.label()}",
                            "data-treatment": "{plan.treatment.label()}",
                            td { "{component.label()}" }
                            td { "{plan.budget.enter_poses}" }
                            td { "{plan.budget.exit_poses}" }
                            td { "{plan.budget.enter_duration_ms()} ms" }
                            td { "{plan.budget.exit_duration_ms()} ms" }
                            td { "{plan.item_stagger_ms()} ms" }
                            td { if plan.pointer_tracks_every_frame() { "yes" } else { "no" } }
                            td { if component.forbids_opacity_fades() { "yes" } else { "no" } }
                        }
                    }
                }
            }
            for (component, plan, enter, enter_poses, exit, exit_poses, identity) in rows {
                section {
                    "data-motion-story": "motion-{component.label()}",
                    "data-treatment": "{plan.treatment.label()}",
                    h4 { "motion-{component.label()}" }
                    code { "{identity}" }
                    div { class: "met-motion-filmstrip", "data-direction": "enter", "data-poses": "{enter_poses}",
                        for (label, timing, style) in enter {
                            div { class: "met-motion-pose", style: "{style}",
                                strong { "{label}" }
                                span { "{timing}" }
                            }
                        }
                    }
                    div { class: "met-motion-filmstrip", "data-direction": "exit", "data-poses": "{exit_poses}",
                        for (label, timing, style) in exit {
                            div { class: "met-motion-pose", style: "{style}",
                                strong { "{label}" }
                                span { "{timing}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One isolated story mount, selected by the routed story state.
#[component]
pub fn StoryDemo(component: String, state: String) -> Element {
    let component = component_from_label(&component).unwrap_or(MotionComponent::Dialog);
    let state = MotionStoryState::from_story_state(&state).unwrap_or(MotionStoryState::HostDefault);
    let plan = resolve_for_state(component, state);
    let identity = fixture_identity(component, state);
    let enter = sample_rows(&samples(&plan.enter));
    let exit = sample_rows(&samples(&plan.exit));
    let enter_poses = enter.len();
    let exit_poses = exit.len();
    let enter_duration = plan.budget.enter_duration_ms();
    let exit_duration = plan.budget.exit_duration_ms();
    let pose_clock = if plan.treatment.runs_pose_clock() { "on" } else { "off" };

    rsx! {
        section {
            "data-met-story": "motion-{component.label()}",
            "data-motion-state": "{state.label()}",
            "data-treatment": "{plan.treatment.label()}",
            "data-enter-poses": "{plan.enter.len()}",
            "data-exit-poses": "{plan.exit.len()}",
            "aria-label": "Motion on twos {component.label()}",
            header {
                h3 { "motion-{component.label()}@{state.label()}" }
                p { "Treatment: {plan.treatment.label()} · pose clock {pose_clock}" }
            }
            p { "Fixture: ", code { "{identity}" } }
            dl {
                dt { "Declared enter poses" }
                dd { "{plan.budget.enter_poses} · {enter_duration} ms" }
                dt { "Declared exit poses" }
                dd { "{plan.budget.exit_poses} · {exit_duration} ms" }
                dt { "Item stagger" }
                dd { "{plan.item_stagger_ms()} ms" }
                dt { "Pointer positions" }
                dd { if plan.pointer_tracks_every_frame() { "every frame" } else { "pose clock" } }
                dt { "Opacity fades" }
                dd { if component.forbids_opacity_fades() { "forbidden" } else { "allowed by host" } }
            }
            div { class: "met-motion-filmstrip", "data-direction": "enter", "data-poses": "{enter_poses}",
                for (label, timing, style) in enter {
                    div { class: "met-motion-pose", style: "{style}",
                        strong { "{label}" }
                        span { "{timing}" }
                    }
                }
            }
            div { class: "met-motion-filmstrip", "data-direction": "exit", "data-poses": "{exit_poses}",
                for (label, timing, style) in exit {
                    div { class: "met-motion-pose", style: "{style}",
                        strong { "{label}" }
                        span { "{timing}" }
                    }
                }
            }
        }
    }
}

/// Story dispatcher used by `StoryPreset`. Returns `None` for unknown ids or
/// states so the caller keeps its explicit missing-preset arm.
#[must_use]
pub fn story_element(story: &str, state: &str) -> Option<Element> {
    let component = component_from_story(story)?;
    let state = MotionStoryState::from_story_state(state)?;
    Some(rsx! {
        StoryDemo { component: component.label().to_string(), state: state.label().to_string() }
    })
}

#[cfg(test)]
mod tests {
    use ratcore::motion_twos::MotionDirection;
    use ratcore::motion_twos::MotionTreatment;
    use ratcore::motion_twos::Pose;

    use super::*;

    const NOTE: &str = include_str!("../../../../docs/motion-twos.md");

    #[test]
    fn the_motion_note_matches_the_declared_budgets() {
        for component in BUDGET_COMPONENTS {
            let evidence = MotionPlan::resolve(component, false, false).evidence();
            let row = format!(
                "| {} | {} | {} ms | {} | {} ms | {} ms | {} ms | {} | {} |",
                component.label(),
                evidence.enter_poses,
                evidence.enter_duration_ms,
                evidence.exit_poses,
                evidence.exit_duration_ms,
                evidence.enter_duration_ms + evidence.exit_duration_ms,
                MotionPlan::resolve(component, true, false).item_stagger_ms(),
                yes_no(evidence.pointer_tracks_every_frame),
                yes_no(evidence.opacity_fades_forbidden),
            );
            assert!(NOTE.contains(&row), "motion note is missing budget row {row}");
        }
        for component in REQUIRED_STORY_COMPONENTS {
            let row = format!("| `motion-{}` | default, on-twos, reduced |", component.label());
            assert!(NOTE.contains(&row), "motion note is missing story row {row}");
        }
    }

    #[test]
    fn stories_isolate_the_default_off_and_opt_in_treatments() {
        for component in REQUIRED_STORY_COMPONENTS {
            let default = resolve_for_state(component, MotionStoryState::HostDefault);
            assert_eq!(default.treatment, MotionTreatment::HostDefault);
            assert_eq!(default.enter.len(), 0);
            assert_eq!(default.exit.len(), 0);

            let on_twos = resolve_for_state(component, MotionStoryState::OnTwos);
            assert_eq!(on_twos.treatment, MotionTreatment::OnTwos);
            assert_eq!(on_twos.enter.len() as u32, component.budget().enter_poses);
            assert_eq!(on_twos.exit.len() as u32, component.budget().exit_poses);
            assert_eq!(on_twos.enter.duration_ms(), component.budget().enter_duration_ms());

            let reduced = resolve_for_state(component, MotionStoryState::Reduced);
            assert_eq!(reduced.treatment, MotionTreatment::Instant);
            assert_eq!(reduced.enter.len(), 1);
            assert_eq!(reduced.exit.len(), 1);
            assert_eq!(reduced.enter.sample(0).expect("settled").pose, Pose::SETTLED);
        }
    }

    #[test]
    fn fixture_identities_are_pinned() {
        let expected = [
            (
                MotionComponent::Dialog,
                MotionStoryState::HostDefault,
                "dialog|default|treatment=host-default|enter=0|exit=0|enter_ms=0|exit_ms=0|item_ms=0|pointer_every_frame=no|no_opacity_fades=yes",
            ),
            (
                MotionComponent::Dialog,
                MotionStoryState::OnTwos,
                "dialog|on-twos|treatment=on-twos|enter=5|exit=3|enter_ms=416|exit_ms=250|item_ms=0|pointer_every_frame=no|no_opacity_fades=yes",
            ),
            (
                MotionComponent::Dialog,
                MotionStoryState::Reduced,
                "dialog|reduced|treatment=instant|enter=1|exit=1|enter_ms=83|exit_ms=83|item_ms=0|pointer_every_frame=no|no_opacity_fades=yes",
            ),
            (
                MotionComponent::Popover,
                MotionStoryState::OnTwos,
                "popover|on-twos|treatment=on-twos|enter=4|exit=2|enter_ms=333|exit_ms=166|item_ms=0|pointer_every_frame=no|no_opacity_fades=yes",
            ),
            (
                MotionComponent::Menu,
                MotionStoryState::OnTwos,
                "menu|on-twos|treatment=on-twos|enter=4|exit=2|enter_ms=333|exit_ms=166|item_ms=83|pointer_every_frame=yes|no_opacity_fades=yes",
            ),
            (
                MotionComponent::Tooltip,
                MotionStoryState::OnTwos,
                "tooltip|on-twos|treatment=on-twos|enter=4|exit=2|enter_ms=333|exit_ms=166|item_ms=0|pointer_every_frame=no|no_opacity_fades=yes",
            ),
            (
                MotionComponent::Tabs,
                MotionStoryState::OnTwos,
                "tabs|on-twos|treatment=on-twos|enter=1|exit=1|enter_ms=83|exit_ms=83|item_ms=0|pointer_every_frame=no|no_opacity_fades=no",
            ),
            (
                MotionComponent::Accordion,
                MotionStoryState::OnTwos,
                "accordion|on-twos|treatment=on-twos|enter=3|exit=2|enter_ms=250|exit_ms=166|item_ms=0|pointer_every_frame=no|no_opacity_fades=no",
            ),
            (
                MotionComponent::Toast,
                MotionStoryState::OnTwos,
                "toast|on-twos|treatment=on-twos|enter=4|exit=2|enter_ms=333|exit_ms=166|item_ms=0|pointer_every_frame=no|no_opacity_fades=yes",
            ),
            (
                MotionComponent::Slider,
                MotionStoryState::Reduced,
                "slider|reduced|treatment=instant|enter=1|exit=1|enter_ms=83|exit_ms=83|item_ms=0|pointer_every_frame=yes|no_opacity_fades=no",
            ),
        ];
        for (component, state, identity) in expected {
            assert_eq!(fixture_identity(component, state), identity);
        }
    }

    #[test]
    fn every_required_story_maps_to_its_component_and_state_set() {
        for component in REQUIRED_STORY_COMPONENTS {
            let story = format!("motion-{}", component.label());
            assert_eq!(component_from_story(&story), Some(component));
        }
        for state in STORY_STATES {
            assert!(MotionStoryState::from_story_state(state).is_some(), "{state} is not routable");
        }
        assert_eq!(component_from_story("motion-unknown"), None);
        assert_eq!(component_from_story("render-progress"), None);
        assert_eq!(MotionStoryState::from_story_state("moving"), None);
    }

    #[test]
    fn pose_samples_start_and_hold_on_the_declared_clock() {
        let plan = resolve_for_state(MotionComponent::Dialog, MotionStoryState::OnTwos);
        let enter = samples(&plan.enter);
        assert_eq!(enter.len(), 5);
        assert_eq!(enter[0].started_ms, 0);
        assert_eq!(enter[1].started_ms, 84);
        assert_eq!(enter[4].started_ms, 334);
        assert!(enter.iter().all(|sample| (82..=84).contains(&sample.hold_ms)));
    }

    #[test]
    fn direction_does_not_change_the_declared_duration_math() {
        let plan = resolve_for_state(MotionComponent::Menu, MotionStoryState::OnTwos);
        assert_eq!(plan.sample(MotionDirection::Enter, 0).expect("enter").index, 0);
        assert_eq!(plan.sample(MotionDirection::Exit, 0).expect("exit").index, 0);
    }
}
