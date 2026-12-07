//! Iced adapter for the shared headless time-input behavior.
//!
//! [`IcedTimeInputAdapter`] owns one accepted [`TimeInputModel`]. Keyboard
//! input arrives as a shared [`LogicalKeystroke`]; pointer input arrives as
//! typed [`IcedTimeInputEvent`] values published by the elements of
//! [`IcedTimeInputAdapter::view`]. A valid candidate is only *proposed*: the
//! caller accepts it with [`IcedTimeInputAdapter::commit_value`].
//!
//! Every event carries the generation observed when it was produced, so a
//! press delivered after the caller replaced the controlled value is rejected
//! by the shared reducer instead of editing a stale draft. The view draws only
//! what the shared projection exposes: step controls appear on the active
//! field, and the commit control appears only while the drafts form a valid
//! candidate. Digit entry, auto-advance, wrap arithmetic, and validation all
//! come from Ratcore.
//!
//! `Tab` is deliberately not mapped: leaving the control belongs to the
//! application's focus traversal, and the shared reducer ignores a field move
//! past either end so the caller can tell the key was not consumed.

use iced::widget::{button, column, row, space, text};
use iced::{Color, Element, Length, Theme};
use ratcore::action_registry::{LogicalKey, LogicalKeystroke};
use ratcore::headless_components::{
    TimeDraftValidity, TimeFieldMovement, TimeFieldRole, TimeInputAction, TimeInputMessage,
    TimeInputModel, TimeInputPart, TimeInputPolicy, TimeInputProjection, TimeInputTransition,
    project_time_input, reduce_time_input,
};
use ratcore::validated_values::ClockTime;

use crate::look::{ControlLook, ControlState};
use crate::theme::IcedThemeProjection;

const FIELD_WIDTH: f32 = 48.0;
const FIELD_HEIGHT: f32 = 40.0;
const STEP_HEIGHT: f32 = 28.0;
const SEPARATOR_WIDTH: f32 = 16.0;
const CONTROL_HEIGHT: f32 = 32.0;
const VIEW_WIDTH: f32 = FIELD_WIDTH * 2.0 + SEPARATOR_WIDTH;

/// Pointer events produced by the elements of [`IcedTimeInputAdapter::view`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcedTimeInputEvent {
    /// A field was pressed.
    Focus {
        /// The pressed field.
        field: TimeFieldRole,
        /// The accepted generation observed when the view was built.
        generation: u64,
    },
    /// The increment control of the active field was pressed.
    Increment {
        /// The accepted generation observed when the view was built.
        generation: u64,
    },
    /// The decrement control of the active field was pressed.
    Decrement {
        /// The accepted generation observed when the view was built.
        generation: u64,
    },
    /// The commit control was pressed.
    RequestCommit {
        /// The accepted generation observed when the view was built.
        generation: u64,
    },
    /// The cancel control was pressed.
    Cancel {
        /// The accepted generation observed when the view was built.
        generation: u64,
    },
}

/// Iced-lifetime-owned adapter around accepted Ratcore time-input behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedTimeInputAdapter {
    model: TimeInputModel,
}

impl IcedTimeInputAdapter {
    /// Constructs an adapter from one caller-controlled accepted value.
    #[must_use]
    pub fn new(accepted: ClockTime, generation: u64, policy: TimeInputPolicy) -> Self {
        Self {
            model: TimeInputModel::new(accepted, generation, policy),
        }
    }

    /// Returns the accepted shared model.
    #[must_use]
    pub const fn model(&self) -> &TimeInputModel {
        &self.model
    }

    /// Returns the shared immutable projection consumed by the Iced view.
    #[must_use]
    pub fn projection(&self) -> TimeInputProjection {
        project_time_input(&self.model)
    }

    /// Normalizes and applies one logical keystroke at the current generation.
    ///
    /// Returns `None` when the keystroke is not a time-input key, so the
    /// caller can route it elsewhere.
    #[must_use]
    pub fn handle_keystroke(&mut self, stroke: &LogicalKeystroke) -> Option<TimeInputTransition> {
        let message = normalize_time_keystroke(stroke, self.model.generation())?;
        Some(reduce_time_input(&mut self.model, message))
    }

    /// Applies one event produced by the elements of [`Self::view`].
    #[must_use]
    pub fn handle_event(&mut self, event: IcedTimeInputEvent) -> TimeInputTransition {
        let message = match event {
            IcedTimeInputEvent::Focus { field, generation } => TimeInputMessage::Focus {
                field,
                expected_generation: generation,
            },
            IcedTimeInputEvent::Increment { generation } => TimeInputMessage::Increment {
                expected_generation: generation,
            },
            IcedTimeInputEvent::Decrement { generation } => TimeInputMessage::Decrement {
                expected_generation: generation,
            },
            IcedTimeInputEvent::RequestCommit { generation } => TimeInputMessage::RequestCommit {
                expected_generation: generation,
            },
            IcedTimeInputEvent::Cancel { generation } => TimeInputMessage::Cancel {
                expected_generation: generation,
            },
        };
        reduce_time_input(&mut self.model, message)
    }

    /// Commits a value after the caller accepts a typed proposal.
    #[must_use]
    pub fn commit_value(&mut self, value: ClockTime, generation: u64) -> TimeInputTransition {
        reduce_time_input(
            &mut self.model,
            TimeInputMessage::Commit {
                value,
                expected_generation: generation,
            },
        )
    }

    /// Atomically replaces the controlled value with a newer generation.
    #[must_use]
    pub fn replace_external(&mut self, value: ClockTime, generation: u64) -> TimeInputTransition {
        reduce_time_input(
            &mut self.model,
            TimeInputMessage::ReplaceExternal { value, generation },
        )
    }

    /// Replaces the candidate reporting policy against the observed generation.
    #[must_use]
    pub fn replace_policy(
        &mut self,
        policy: TimeInputPolicy,
        generation: u64,
    ) -> TimeInputTransition {
        reduce_time_input(
            &mut self.model,
            TimeInputMessage::ReplacePolicy {
                policy,
                expected_generation: generation,
            },
        )
    }

    /// Builds the control for the current projection.
    ///
    /// Increment and decrement controls are drawn only on the active field and
    /// only when the projection lists them; the commit control is drawn only
    /// while the projection lists the commit action. Layout is fixed so each
    /// control has one predictable cell.
    pub fn view<'a, Message>(
        &self,
        theme: &IcedThemeProjection,
        on_event: impl Fn(IcedTimeInputEvent) -> Message,
    ) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let projection = self.projection();
        let generation = projection.generation;
        let ink = theme.color("text").unwrap_or_default();

        let mut fields: Vec<Element<'a, Message>> = Vec::with_capacity(projection.parts.len());
        for part in &projection.parts {
            match part {
                TimeInputPart::Field {
                    role,
                    label,
                    active,
                    validity,
                    actions,
                    ..
                } => {
                    let step = |action: TimeInputAction, symbol: &'static str, message: Message| {
                        if *active && actions.contains(&action) {
                            control_button(
                                theme,
                                symbol,
                                Length::Fixed(FIELD_WIDTH),
                                STEP_HEIGHT,
                                message,
                            )
                        } else {
                            space().width(FIELD_WIDTH).height(STEP_HEIGHT).into()
                        }
                    };
                    let look = ControlLook::new(
                        theme,
                        ControlState {
                            focused: *active,
                            invalid: *validity == TimeDraftValidity::OutOfRange,
                            ..ControlState::default()
                        },
                    );
                    let focusable = actions.contains(&TimeInputAction::Focus);
                    let field = button(text(label.clone()).center())
                        .width(FIELD_WIDTH)
                        .height(FIELD_HEIGHT)
                        .padding(0)
                        .on_press_maybe(focusable.then(|| {
                            on_event(IcedTimeInputEvent::Focus {
                                field: *role,
                                generation,
                            })
                        }))
                        .style(move |_: &Theme, status| look.style(status));
                    fields.push(
                        column![
                            step(
                                TimeInputAction::Increment,
                                "+",
                                on_event(IcedTimeInputEvent::Increment { generation }),
                            ),
                            Element::from(field),
                            step(
                                TimeInputAction::Decrement,
                                "-",
                                on_event(IcedTimeInputEvent::Decrement { generation }),
                            ),
                        ]
                        .into(),
                    );
                }
                TimeInputPart::Separator { label, .. } => fields.push(separator(label, ink)),
            }
        }

        let cancel = if projection.actions.contains(&TimeInputAction::Cancel) {
            control_button(
                theme,
                "Cancel",
                Length::Fixed(VIEW_WIDTH / 2.0),
                CONTROL_HEIGHT,
                on_event(IcedTimeInputEvent::Cancel { generation }),
            )
        } else {
            space()
                .width(VIEW_WIDTH / 2.0)
                .height(CONTROL_HEIGHT)
                .into()
        };
        let commit = if projection.actions.contains(&TimeInputAction::Commit) {
            control_button(
                theme,
                "OK",
                Length::Fixed(VIEW_WIDTH / 2.0),
                CONTROL_HEIGHT,
                on_event(IcedTimeInputEvent::RequestCommit { generation }),
            )
        } else {
            space()
                .width(VIEW_WIDTH / 2.0)
                .height(CONTROL_HEIGHT)
                .into()
        };
        column![row(fields), row![cancel, commit]]
            .width(VIEW_WIDTH)
            .into()
    }
}

fn separator<'a, Message: 'a>(content: &'static str, color: Color) -> Element<'a, Message> {
    text(content)
        .width(SEPARATOR_WIDTH)
        .height(STEP_HEIGHT * 2.0 + FIELD_HEIGHT)
        .center()
        .color(color)
        .into()
}

fn control_button<'a, Message: Clone + 'a>(
    theme: &IcedThemeProjection,
    content: &'static str,
    width: Length,
    height: f32,
    message: Message,
) -> Element<'a, Message> {
    let look = ControlLook::new(theme, ControlState::default());
    button(text(content).center())
        .width(width)
        .height(height)
        .padding(0)
        .on_press(message)
        .style(move |_: &Theme, status| look.style(status))
        .into()
}

/// Maps a shared keystroke to a time-input message at an observed generation.
///
/// A keystroke carrying any modifier is never a time-input key: modified
/// strokes belong to shortcut routing. Only ASCII digits enter a draft.
#[must_use]
pub fn normalize_time_keystroke(
    stroke: &LogicalKeystroke,
    expected_generation: u64,
) -> Option<TimeInputMessage> {
    if !stroke.modifiers().is_empty() {
        return None;
    }
    match stroke.key() {
        LogicalKey::Character(character) => character
            .to_digit(10)
            .and_then(|value| u8::try_from(value).ok())
            .map(|digit| TimeInputMessage::Digit {
                digit,
                expected_generation,
            }),
        LogicalKey::ArrowUp => Some(TimeInputMessage::Increment {
            expected_generation,
        }),
        LogicalKey::ArrowDown => Some(TimeInputMessage::Decrement {
            expected_generation,
        }),
        LogicalKey::ArrowLeft => Some(TimeInputMessage::MoveField {
            movement: TimeFieldMovement::Previous,
            expected_generation,
        }),
        LogicalKey::ArrowRight => Some(TimeInputMessage::MoveField {
            movement: TimeFieldMovement::Next,
            expected_generation,
        }),
        LogicalKey::Enter => Some(TimeInputMessage::RequestCommit {
            expected_generation,
        }),
        LogicalKey::Escape => Some(TimeInputMessage::Cancel {
            expected_generation,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use iced::{Event, Point, mouse};
    use ratcore::action_registry::KeyModifier;
    use ratcore::headless_components::{
        TimeCommitPolicy, TimeInputDiagnosticCode, TimeInputEvent, TimeInputIntent,
        TimeInputTransitionKind,
    };

    use super::*;
    use crate::headless::HeadlessSurface;
    use crate::theme::built_in_iced_themes;

    const GENERATION: u64 = 7;
    const VIEW_HEIGHT: f32 = STEP_HEIGHT * 2.0 + FIELD_HEIGHT + CONTROL_HEIGHT;
    const FIELD_CENTER_Y: f32 = STEP_HEIGHT + FIELD_HEIGHT / 2.0;
    const INCREMENT_CENTER_Y: f32 = STEP_HEIGHT / 2.0;
    const DECREMENT_CENTER_Y: f32 = STEP_HEIGHT + FIELD_HEIGHT + STEP_HEIGHT / 2.0;
    const CONTROL_CENTER_Y: f32 = STEP_HEIGHT * 2.0 + FIELD_HEIGHT + CONTROL_HEIGHT / 2.0;
    const HOUR_CENTER_X: f32 = FIELD_WIDTH / 2.0;
    const MINUTE_CENTER_X: f32 = FIELD_WIDTH + SEPARATOR_WIDTH + FIELD_WIDTH / 2.0;
    const CANCEL_CENTER_X: f32 = VIEW_WIDTH / 4.0;
    const COMMIT_CENTER_X: f32 = VIEW_WIDTH * 3.0 / 4.0;

    fn clock(hour: u8, minute: u8) -> ClockTime {
        ClockTime::new(hour, minute).expect("valid test time")
    }

    fn adapter_with(policy: TimeCommitPolicy) -> IcedTimeInputAdapter {
        IcedTimeInputAdapter::new(clock(9, 5), GENERATION, TimeInputPolicy { commit: policy })
    }

    fn adapter() -> IcedTimeInputAdapter {
        adapter_with(TimeCommitPolicy::Explicit)
    }

    fn theme() -> IcedThemeProjection {
        built_in_iced_themes().expect("built-in themes")[0].clone()
    }

    fn stroke(key: LogicalKey) -> LogicalKeystroke {
        LogicalKeystroke::try_new(key, Vec::new()).expect("unmodified keystroke")
    }

    fn type_digits(adapter: &mut IcedTimeInputAdapter, digits: &str) {
        for digit in digits.chars() {
            let _ = adapter.handle_keystroke(&stroke(LogicalKey::Character(digit)));
        }
    }

    fn surface() -> HeadlessSurface {
        let size = |edge: f32| edge.ceil() as u32;
        HeadlessSurface::new(size(VIEW_WIDTH), size(VIEW_HEIGHT), Color::WHITE)
            .expect("headless surface")
    }

    fn press_at(
        surface: &mut HeadlessSurface,
        adapter: &IcedTimeInputAdapter,
        point: Point,
    ) -> Vec<IcedTimeInputEvent> {
        let press = [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ];
        surface.dispatch(
            adapter.view(&theme(), |event| event),
            &press,
            mouse::Cursor::Available(point),
        )
    }

    fn render_hash(adapter: &IcedTimeInputAdapter) -> String {
        surface()
            .render(adapter.view(&theme(), |event| event), &Theme::Light)
            .blake3()
    }

    #[test]
    fn keystrokes_normalize_to_shared_messages_without_native_objects() {
        let generation = GENERATION;
        let mut cases = vec![
            (
                LogicalKey::ArrowUp,
                Some(TimeInputMessage::Increment {
                    expected_generation: generation,
                }),
            ),
            (
                LogicalKey::ArrowDown,
                Some(TimeInputMessage::Decrement {
                    expected_generation: generation,
                }),
            ),
            (
                LogicalKey::ArrowLeft,
                Some(TimeInputMessage::MoveField {
                    movement: TimeFieldMovement::Previous,
                    expected_generation: generation,
                }),
            ),
            (
                LogicalKey::ArrowRight,
                Some(TimeInputMessage::MoveField {
                    movement: TimeFieldMovement::Next,
                    expected_generation: generation,
                }),
            ),
            (
                LogicalKey::Enter,
                Some(TimeInputMessage::RequestCommit {
                    expected_generation: generation,
                }),
            ),
            (
                LogicalKey::Escape,
                Some(TimeInputMessage::Cancel {
                    expected_generation: generation,
                }),
            ),
            (LogicalKey::Tab, None),
            (LogicalKey::Space, None),
            (LogicalKey::Backspace, None),
            (LogicalKey::Character('a'), None),
            (LogicalKey::Character('-'), None),
            (LogicalKey::Character('\u{663}'), None),
            (LogicalKey::Function(2), None),
        ];
        for digit in '0'..='9' {
            cases.push((
                LogicalKey::Character(digit),
                Some(TimeInputMessage::Digit {
                    digit: u8::try_from(digit.to_digit(10).unwrap()).unwrap(),
                    expected_generation: generation,
                }),
            ));
        }
        for (key, expected) in cases {
            assert_eq!(
                normalize_time_keystroke(&stroke(key.clone()), generation),
                expected,
                "{key:?}"
            );
        }
    }

    #[test]
    fn modified_keystrokes_are_not_time_input_keys() {
        for modifier in [KeyModifier::Control, KeyModifier::Alt, KeyModifier::Shift] {
            for key in [
                LogicalKey::Character('5'),
                LogicalKey::ArrowUp,
                LogicalKey::Enter,
            ] {
                let modified = LogicalKeystroke::try_new(key.clone(), vec![modifier.clone()])
                    .expect("modified keystroke");
                assert_eq!(
                    normalize_time_keystroke(&modified, GENERATION),
                    None,
                    "{modifier:?}+{key:?}"
                );
                let mut adapter = adapter();
                let before = adapter.clone();
                assert!(adapter.handle_keystroke(&modified).is_none());
                assert_eq!(adapter, before);
            }
        }
    }

    #[test]
    fn typed_digits_follow_the_shared_sequence_exactly() {
        let mut adapter = adapter_with(TimeCommitPolicy::ProposeWhenValid);
        let mut direct = TimeInputModel::new(
            clock(9, 5),
            GENERATION,
            TimeInputPolicy {
                commit: TimeCommitPolicy::ProposeWhenValid,
            },
        );
        for digit in ['1', '4', '3', '0'] {
            let through_adapter = adapter.handle_keystroke(&stroke(LogicalKey::Character(digit)));
            let through_reducer = reduce_time_input(
                &mut direct,
                TimeInputMessage::Digit {
                    digit: u8::try_from(digit.to_digit(10).unwrap()).unwrap(),
                    expected_generation: GENERATION,
                },
            );
            assert_eq!(through_adapter, Some(through_reducer), "digit {digit}");
            assert_eq!(adapter.model(), &direct, "digit {digit}");
        }
        assert_eq!(adapter.model().candidate(), Some(clock(14, 30)));
        assert_eq!(
            adapter.model().accepted(),
            clock(9, 5),
            "typing never commits"
        );
    }

    #[test]
    fn the_second_hour_digit_requests_focus_on_the_minute_field() {
        let mut adapter = adapter();
        type_digits(&mut adapter, "1");
        let second = adapter
            .handle_keystroke(&stroke(LogicalKey::Character('4')))
            .expect("a digit is a time key");
        assert!(
            second
                .intents
                .contains(&TimeInputIntent::FocusRequested(TimeFieldRole::Minute))
        );
        assert!(
            second
                .events
                .contains(&TimeInputEvent::FocusChanged(TimeFieldRole::Minute))
        );
        assert_eq!(adapter.model().active(), TimeFieldRole::Minute);
    }

    #[test]
    fn event_scripts_apply_exactly_what_the_shared_reducer_applies() {
        let mut adapter = adapter();
        let mut direct = TimeInputModel::new(clock(9, 5), GENERATION, TimeInputPolicy::default());
        let script = [
            (
                IcedTimeInputEvent::Focus {
                    field: TimeFieldRole::Minute,
                    generation: GENERATION,
                },
                TimeInputMessage::Focus {
                    field: TimeFieldRole::Minute,
                    expected_generation: GENERATION,
                },
            ),
            (
                IcedTimeInputEvent::Increment {
                    generation: GENERATION,
                },
                TimeInputMessage::Increment {
                    expected_generation: GENERATION,
                },
            ),
            (
                IcedTimeInputEvent::Decrement {
                    generation: GENERATION,
                },
                TimeInputMessage::Decrement {
                    expected_generation: GENERATION,
                },
            ),
            (
                IcedTimeInputEvent::RequestCommit {
                    generation: GENERATION,
                },
                TimeInputMessage::RequestCommit {
                    expected_generation: GENERATION,
                },
            ),
            (
                IcedTimeInputEvent::Cancel {
                    generation: GENERATION,
                },
                TimeInputMessage::Cancel {
                    expected_generation: GENERATION,
                },
            ),
        ];
        for (event, message) in script {
            let through_adapter = adapter.handle_event(event);
            let through_reducer = reduce_time_input(&mut direct, message);
            assert_eq!(through_adapter, through_reducer, "{event:?}");
            assert_eq!(adapter.model(), &direct, "{event:?}");
        }
    }

    #[test]
    fn a_proposal_waits_for_the_caller_commit() {
        let mut adapter = adapter();
        type_digits(&mut adapter, "1430");
        let requested = adapter.handle_event(IcedTimeInputEvent::RequestCommit {
            generation: GENERATION,
        });
        assert_eq!(
            requested.intents,
            vec![TimeInputIntent::TimeChangeProposed(clock(14, 30))]
        );
        assert_eq!(
            adapter.model().accepted(),
            clock(9, 5),
            "the caller has not committed"
        );

        let committed = adapter.commit_value(clock(14, 30), GENERATION);
        assert_eq!(
            committed.intents,
            vec![TimeInputIntent::TimeCommitted(clock(14, 30))]
        );
        assert_eq!(adapter.model().accepted(), clock(14, 30));
        assert_eq!(adapter.model().generation(), GENERATION + 1);

        let mismatched = adapter.commit_value(clock(1, 1), GENERATION + 1);
        assert_eq!(mismatched.kind, TimeInputTransitionKind::Rejected);
        assert_eq!(
            mismatched.diagnostics[0].code,
            TimeInputDiagnosticCode::CandidateMismatch
        );
    }

    #[test]
    fn an_event_built_for_an_older_generation_is_rejected_and_preserves_state() {
        let mut adapter = adapter();
        let stale = [
            IcedTimeInputEvent::Focus {
                field: TimeFieldRole::Minute,
                generation: GENERATION,
            },
            IcedTimeInputEvent::Increment {
                generation: GENERATION,
            },
            IcedTimeInputEvent::Decrement {
                generation: GENERATION,
            },
            IcedTimeInputEvent::RequestCommit {
                generation: GENERATION,
            },
            IcedTimeInputEvent::Cancel {
                generation: GENERATION,
            },
        ];
        let replaced = adapter.replace_external(clock(20, 15), GENERATION + 1);
        assert_eq!(replaced.kind, TimeInputTransitionKind::Accepted);
        let before = adapter.clone();
        for event in stale {
            let outcome = adapter.handle_event(event);
            assert_eq!(outcome.kind, TimeInputTransitionKind::Rejected, "{event:?}");
            assert!(outcome.intents.is_empty(), "{event:?}");
            assert_eq!(
                outcome.diagnostics[0].code,
                TimeInputDiagnosticCode::StaleGeneration,
                "{event:?}"
            );
            assert_eq!(adapter, before, "{event:?}");
        }
    }

    #[test]
    fn malformed_replacements_return_the_shared_diagnostic() {
        let mut adapter = adapter();
        let before = adapter.clone();
        let not_newer = adapter.replace_external(clock(1, 2), GENERATION);
        assert_eq!(not_newer.kind, TimeInputTransitionKind::Rejected);
        assert_eq!(
            not_newer.diagnostics[0].code,
            TimeInputDiagnosticCode::NonMonotonicGeneration
        );
        let stale_policy = adapter.replace_policy(TimeInputPolicy::default(), GENERATION + 5);
        assert_eq!(stale_policy.kind, TimeInputTransitionKind::Rejected);
        assert_eq!(adapter, before);

        let changed = adapter.replace_policy(
            TimeInputPolicy {
                commit: TimeCommitPolicy::ProposeWhenValid,
            },
            GENERATION,
        );
        assert_eq!(changed.kind, TimeInputTransitionKind::Accepted);
    }

    #[test]
    fn pointer_reaches_fields_and_only_the_active_field_has_step_controls() {
        let mut surface = surface();
        let mut adapter = adapter();
        let event = |field| IcedTimeInputEvent::Focus {
            field,
            generation: GENERATION,
        };
        let at = |x: f32, y: f32| Point::new(x, y);

        assert_eq!(
            press_at(&mut surface, &adapter, at(HOUR_CENTER_X, FIELD_CENTER_Y)),
            vec![event(TimeFieldRole::Hour)]
        );
        assert_eq!(
            press_at(&mut surface, &adapter, at(MINUTE_CENTER_X, FIELD_CENTER_Y)),
            vec![event(TimeFieldRole::Minute)]
        );

        // The hour field is active: its steps publish, the minute field's do not.
        let hour_steps = [
            (
                INCREMENT_CENTER_Y,
                IcedTimeInputEvent::Increment {
                    generation: GENERATION,
                },
            ),
            (
                DECREMENT_CENTER_Y,
                IcedTimeInputEvent::Decrement {
                    generation: GENERATION,
                },
            ),
        ];
        for (y, expected) in hour_steps {
            assert_eq!(
                press_at(&mut surface, &adapter, at(HOUR_CENTER_X, y)),
                vec![expected]
            );
            assert!(
                press_at(&mut surface, &adapter, at(MINUTE_CENTER_X, y)).is_empty(),
                "an inactive field has no step control"
            );
        }

        // Focusing the minute field moves the step controls with it.
        let _ = adapter.handle_event(event(TimeFieldRole::Minute));
        assert!(
            press_at(
                &mut surface,
                &adapter,
                at(HOUR_CENTER_X, INCREMENT_CENTER_Y)
            )
            .is_empty()
        );
        assert_eq!(
            press_at(
                &mut surface,
                &adapter,
                at(MINUTE_CENTER_X, INCREMENT_CENTER_Y)
            ),
            vec![IcedTimeInputEvent::Increment {
                generation: GENERATION
            }]
        );
    }

    #[test]
    fn the_commit_control_appears_only_while_the_drafts_form_a_valid_candidate() {
        let mut surface = surface();
        let mut adapter = adapter();
        let commit_point = Point::new(COMMIT_CENTER_X, CONTROL_CENTER_Y);
        let cancel_point = Point::new(CANCEL_CENTER_X, CONTROL_CENTER_Y);
        assert_eq!(
            press_at(&mut surface, &adapter, commit_point),
            vec![IcedTimeInputEvent::RequestCommit {
                generation: GENERATION
            }],
            "the accepted drafts are a valid candidate"
        );

        // Move to the minute field and type 99: a complete but out-of-range draft.
        let _ = adapter.handle_event(IcedTimeInputEvent::Focus {
            field: TimeFieldRole::Minute,
            generation: GENERATION,
        });
        type_digits(&mut adapter, "99");
        assert_eq!(adapter.model().candidate(), None);
        assert!(
            press_at(&mut surface, &adapter, commit_point).is_empty(),
            "an invalid draft cannot be committed"
        );
        assert_eq!(
            press_at(&mut surface, &adapter, cancel_point),
            vec![IcedTimeInputEvent::Cancel {
                generation: GENERATION
            }],
            "cancel stays available to recover from an invalid draft"
        );

        // The shared reducer would also refuse the commit if it were delivered anyway.
        let forced = adapter.handle_event(IcedTimeInputEvent::RequestCommit {
            generation: GENERATION,
        });
        assert_eq!(forced.kind, TimeInputTransitionKind::Rejected);
        assert_eq!(
            forced.diagnostics[0].code,
            TimeInputDiagnosticCode::InvalidCandidate
        );
    }

    #[test]
    fn the_view_is_deterministic_and_reflects_the_active_field_and_drafts() {
        let mut adapter = adapter();
        let base = render_hash(&adapter);
        assert_eq!(base, render_hash(&adapter), "rendering is deterministic");

        let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowRight));
        let minute_active = render_hash(&adapter);
        assert_ne!(
            base, minute_active,
            "the focus ring and step controls follow focus"
        );

        let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowUp));
        assert_ne!(
            minute_active,
            render_hash(&adapter),
            "the stepped draft is drawn"
        );
    }
}

#[cfg(test)]
mod target_size_tests {
    use super::*;

    #[test]
    fn time_input_controls_meet_the_wcag_minimum_target() {
        assert!(FIELD_WIDTH >= 24.0, "field width {FIELD_WIDTH}");
        assert!(STEP_HEIGHT >= 24.0, "step height {STEP_HEIGHT}");
        assert!(CONTROL_HEIGHT >= 24.0, "control height {CONTROL_HEIGHT}");
    }
}
