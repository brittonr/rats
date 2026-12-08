//! Mounted motion-on-twos fixture.
//!
//! Every named motion story is mounted three times: default (treatment off),
//! explicit opt-in on the declared 12-poses-per-second clock, and the platform
//! reduced-motion preference. The fixture owns no timer: the caller sets the
//! elapsed clock, the reducer samples the held pose, and the fixture paints the
//! supplied transform plus bounded `data-motion-*` facts.
//!
//! This surface exposes only the fixture IDs and the declared story set. It is
//! not a general animation API and does not read storage, time, or the network.

use dioxus::prelude::*;
use ratcore::motion_twos::MotionComponent;
use ratcore::motion_twos::MotionDirection;
use ratcore::motion_twos::MotionPlan;
use ratcore::motion_twos::MotionTreatment;
use ratcore::motion_twos::POSE_CLOCK_FPS;
use ratcore::motion_twos::Pose;
use ratcore::motion_twos::pose_duration_ms;
use ratcore::motion_twos::pose_started_ms;

const FIXTURE_ID: &str = "mounted-motion.meteorite.v1";

/// Stories with a declared budget and a gallery mount.
const STORIES: [MotionComponent; 8] = [
    MotionComponent::Dialog,
    MotionComponent::Popover,
    MotionComponent::Menu,
    MotionComponent::Tooltip,
    MotionComponent::Tabs,
    MotionComponent::Accordion,
    MotionComponent::Toast,
    MotionComponent::Slider,
];

const STAGE_WIDTH_PX: u16 = 72;
const STAGE_HEIGHT_PX: u16 = 48;
const LAYER_STYLE: &str = "width: 32px; height: 32px; box-sizing: border-box; background: #e0b050; border: 2px solid #4aa3df; transform-origin: 50% 50%; transition: none;";

/// One mounted story state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FixtureState {
    /// Treatment off: host styling, no pose clock.
    Default,
    /// Explicit opt-in: the declared pose clock.
    OnTwos,
    /// Platform preference: one settled drawing.
    Reduced,
}

impl FixtureState {
    const ALL: [Self; 3] = [Self::Default, Self::OnTwos, Self::Reduced];

    const fn label(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::OnTwos => "on-twos",
            Self::Reduced => "reduced",
        }
    }

    const fn requested(self) -> bool {
        matches!(self, Self::OnTwos | Self::Reduced)
    }

    const fn reduced(self) -> bool {
        matches!(self, Self::Reduced)
    }
}

/// Mounts every named motion story in its default, opt-in, and reduced states.
#[component]
pub fn BrowserMountedMotionFixture() -> Element {
    rsx! {
        section {
            id: "mounted-motion-runtime-fixture",
            "data-mounted-motion-fixture": FIXTURE_ID,
            "data-mounted-motion-ready": "true",
            "data-motion-pose-clock-fps": "{POSE_CLOCK_FPS}",
            "data-motion-story-count": "{STORIES.len()}",
            style: "margin: 0; padding: 0; font-family: monospace; font-size: 12px;",
            h2 { "Mounted motion on twos" }
            p {
                "Default is off. Opt-in holds the declared 12 poses/s; reduced motion settles instantly."
            }
            for component in STORIES {
                article {
                    "data-motion-component": "{component.label()}",
                    style: "margin: 0; padding: 0;",
                    h3 { style: "margin: 0; padding: 0;", "motion-{component.label()}" }
                    for state in FixtureState::ALL {
                        div {
                            "data-motion-mount": "{component.label()}:{state.label()}",
                            style: "margin: 0; padding: 0;",
                            h4 {
                                style: "margin: 0; padding: 0;",
                                "{component.label()} @ {state.label()}"
                            }
                            for direction in [MotionDirection::Enter, MotionDirection::Exit] {
                                MotionDirectionStage { component, state, direction }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One story state and direction, with a caller-owned elapsed clock.
#[component]
fn MotionDirectionStage(
    component: MotionComponent,
    state: FixtureState,
    direction: MotionDirection,
) -> Element {
    let mut clock = use_signal(|| 0_u32);
    let elapsed = clock();
    let plan = MotionPlan::resolve(component, state.requested(), state.reduced());
    let direction_label = direction_label(direction);
    let declared = declared_poses(component, direction);
    let duration = pose_duration_ms(declared);
    let sample = plan.sample(direction, elapsed);
    let pose = sample.map_or(Pose::SETTLED, |sample| sample.pose);
    let pose_index = match (plan.treatment, sample) {
        (MotionTreatment::OnTwos, Some(sample)) => sample.index.to_string(),
        _ => String::from("settled"),
    };
    let transform = format!(
        "transform: scale({}) translate({}px, {}px); transition: none;",
        scale_css(pose.scale_permille),
        pose.translate_x_px,
        pose.translate_y_px
    );
    let windows = pose_windows(declared);
    let on_twos = plan.treatment == MotionTreatment::OnTwos;

    rsx! {
        div {
            "data-motion-story": "{component.label()}",
            "data-motion-state": "{state.label()}",
            "data-motion-direction": "{direction_label}",
            "data-motion-treatment": "{plan.treatment.label()}",
            "data-motion-reduced-motion": if state.reduced() { "yes" } else { "no" },
            "data-motion-clock-ms": "{elapsed}",
            "data-motion-clock-fps": "{POSE_CLOCK_FPS}",
            "data-motion-pose-index": "{pose_index}",
            "data-motion-pose-count": "{declared}",
            "data-motion-duration-ms": "{duration}",
            div {
                "data-motion-stage": "true",
                style: "width: {STAGE_WIDTH_PX}px; height: {STAGE_HEIGHT_PX}px; box-sizing: border-box; background: #0b1220; border: 2px solid #33415c; display: flex; align-items: center; justify-content: center; overflow: hidden;",
                div {
                    "data-motion-layer": "true",
                    style: "{LAYER_STYLE} {transform}",
                }
            }
            div {
                "data-motion-controls": "true",
                for (index, start, hold) in windows {
                    button {
                        r#type: "button",
                        "data-motion-sample-index": "{index}",
                        "data-motion-sample-phase": "boundary",
                        "data-motion-sample-clock-ms": "{start}",
                        "data-motion-sample-expected-index": if on_twos { index.to_string() } else { String::from("settled") },
                        onclick: move |_| clock.set(start),
                        "pose {index} · {start} ms"
                    }
                    if on_twos {
                        button {
                            r#type: "button",
                            "data-motion-sample-index": "{index}",
                            "data-motion-sample-phase": "mid",
                            "data-motion-sample-clock-ms": "{start + hold / 2}",
                            "data-motion-sample-expected-index": "{index}",
                            onclick: move |_| clock.set(start + hold / 2),
                            "hold {index} · {start + hold / 2} ms"
                        }
                    }
                }
                button {
                    r#type: "button",
                    "data-motion-sample-phase": "end",
                    "data-motion-sample-clock-ms": "{duration}",
                    "data-motion-sample-expected-index": "settled",
                    onclick: move |_| clock.set(duration),
                    "end · {duration} ms"
                }
            }
        }
    }
}

const fn direction_label(direction: MotionDirection) -> &'static str {
    match direction {
        MotionDirection::Enter => "enter",
        MotionDirection::Exit => "exit",
    }
}

fn declared_poses(component: MotionComponent, direction: MotionDirection) -> u32 {
    match direction {
        MotionDirection::Enter => component.budget().enter_poses,
        MotionDirection::Exit => component.budget().exit_poses,
    }
}

/// Declared `(index, start, hold)` windows for one direction.
fn pose_windows(declared: u32) -> Vec<(u32, u32, u32)> {
    let duration = pose_duration_ms(declared);
    (0..declared)
        .map(|index| {
            let start = pose_started_ms(index);
            let next = if index + 1 == declared {
                duration
            } else {
                pose_started_ms(index + 1)
            };
            (index, start, next - start)
        })
        .collect()
}

fn scale_css(permille: u16) -> String {
    format!("{}.{:03}", permille / 1_000, permille % 1_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_states_resolve_to_the_declared_treatments() {
        for component in STORIES {
            let default = MotionPlan::resolve(component, false, false);
            assert_eq!(default.treatment, MotionTreatment::HostDefault);
            assert!(default.enter.is_empty());
            assert!(default.exit.is_empty());

            let on_twos = MotionPlan::resolve(component, true, false);
            assert_eq!(on_twos.treatment, MotionTreatment::OnTwos);
            assert_eq!(on_twos.enter.len() as u32, component.budget().enter_poses);
            assert_eq!(on_twos.exit.len() as u32, component.budget().exit_poses);

            let reduced = MotionPlan::resolve(component, true, true);
            assert_eq!(reduced.treatment, MotionTreatment::Instant);
            assert_eq!(reduced.enter.len(), 1);
            assert_eq!(reduced.exit.len(), 1);
            assert_eq!(reduced.enter.sample(0).map(|sample| sample.pose), Some(Pose::SETTLED));
        }
    }

    #[test]
    fn every_mounted_story_declares_three_states() {
        assert_eq!(FixtureState::ALL.len(), 3);
        assert_eq!(STORIES.len(), 8);
        for state in FixtureState::ALL {
            assert_eq!(
                MotionPlan::resolve(MotionComponent::Dialog, state.requested(), state.reduced()).treatment,
                match state {
                    FixtureState::Default => MotionTreatment::HostDefault,
                    FixtureState::OnTwos => MotionTreatment::OnTwos,
                    FixtureState::Reduced => MotionTreatment::Instant,
                }
            );
        }
    }

    #[test]
    fn pose_windows_hold_every_declared_slot_at_twelve_pixels_per_second() {
        for component in STORIES {
            for direction in [MotionDirection::Enter, MotionDirection::Exit] {
                let declared = declared_poses(component, direction);
                let windows = pose_windows(declared);
                assert_eq!(windows.len() as u32, declared);
                assert_eq!(windows[0].1, 0);
                let (mut index, mut start, mut hold) = windows[0];
                for (next_index, next_start, next_hold) in windows.into_iter().skip(1) {
                    assert_eq!(next_index, index + 1);
                    assert_eq!(start + hold, next_start, "{component:?} {direction:?}");
                    index = next_index;
                    start = next_start;
                    hold = next_hold;
                }
                assert_eq!(start + hold, pose_duration_ms(declared));
            }
        }
    }

    #[test]
    fn mid_hold_samples_stay_inside_the_declared_pose() {
        for component in STORIES {
            let plan = MotionPlan::resolve(component, true, false);
            for direction in [MotionDirection::Enter, MotionDirection::Exit] {
                let declared = declared_poses(component, direction);
                for (index, start, hold) in pose_windows(declared) {
                    let sample = plan.sample(direction, start).expect("pose boundary");
                    assert_eq!(sample.index, index);
                    let mid = plan.sample(direction, start + hold / 2).expect("held pose");
                    assert_eq!(mid.index, index);
                    assert_eq!(mid.pose, sample.pose);
                }
            }
        }
    }
}
