use super::*;

fn key(code: KeyCode, modifiers: KeyModifiers) -> Message {
    key_at(code, modifiers, std::time::Instant::now())
}

fn key_at(code: KeyCode, modifiers: KeyModifiers, observed_at: std::time::Instant) -> Message {
    use ratcore::action_registry::{KeyModifier, LogicalKey, LogicalKeystroke};

    let logical_key = match code {
        KeyCode::Backspace => LogicalKey::Backspace,
        KeyCode::Enter => LogicalKey::Enter,
        KeyCode::Left => LogicalKey::ArrowLeft,
        KeyCode::Right => LogicalKey::ArrowRight,
        KeyCode::Up => LogicalKey::ArrowUp,
        KeyCode::Down => LogicalKey::ArrowDown,
        KeyCode::Home => LogicalKey::Home,
        KeyCode::End => LogicalKey::End,
        KeyCode::PageUp => LogicalKey::PageUp,
        KeyCode::PageDown => LogicalKey::PageDown,
        KeyCode::Tab | KeyCode::BackTab => LogicalKey::Tab,
        KeyCode::Delete => LogicalKey::Delete,
        KeyCode::Insert => LogicalKey::Insert,
        KeyCode::F(number) => LogicalKey::Function(number),
        KeyCode::Char(' ') => LogicalKey::Space,
        KeyCode::Char(value) => LogicalKey::Character(value),
        KeyCode::Esc => LogicalKey::Escape,
    };
    let mut logical_modifiers = Vec::new();
    for (test, logical) in [
        (KeyModifiers::CONTROL, KeyModifier::Control),
        (KeyModifiers::ALT, KeyModifier::Alt),
        (KeyModifiers::SHIFT, KeyModifier::Shift),
        (KeyModifiers::META, KeyModifier::Meta),
        (KeyModifiers::SUPER, KeyModifier::Super),
    ] {
        if modifiers.contains(test) {
            logical_modifiers.push(logical);
        }
    }
    let logical_stroke = LogicalKeystroke::try_new(logical_key, logical_modifiers)
        .expect("application test key is representable");
    Message::Input {
        input: Input::Key(KeyInput {
            code,
            modifiers,
            logical_stroke,
        }),
        observed_at,
    }
}

fn observe_motion(app: &mut crate::App) {
    let transition = update(
        app,
        Message::MotionPreference(ratcore::animation_parity::AnimationMotionPreference::FullMotion),
    );
    assert_eq!(transition.kind, TransitionKind::Accepted);
}

#[test]
fn typed_messages_accept_preserve_and_ignore_without_terminal_setup() {
    let mut app = crate::App::new();
    observe_motion(&mut app);
    let initial_tick = app.tick;

    let ignored = update(&mut app, Message::IgnoredInput);
    assert_eq!(app.tick, initial_tick);
    assert_eq!(ignored.kind, TransitionKind::Rejected);
    assert_eq!(ignored.invalidation, Invalidation::none());
    assert!(ignored.effects.is_empty());
    assert_eq!(ignored.diagnostics[0].code, DiagnosticCode::IgnoredInput);

    let unsupported = update(
        &mut app,
        Message::UnsupportedInput(InputDiagnostic {
            code: InputDiagnosticCode::RepeatExcluded,
        }),
    );
    assert_eq!(app.tick, initial_tick);
    assert_eq!(unsupported.kind, TransitionKind::Rejected);
    assert_eq!(unsupported.invalidation, Invalidation::none());
    assert_eq!(
        unsupported.diagnostics[0].code,
        DiagnosticCode::UnsupportedInput
    );

    let resized = update(
        &mut app,
        Message::Resize {
            columns: 120,
            rows: 40,
        },
    );
    assert!(resized.invalidation.should_redraw);
    assert_eq!(resized.kind, TransitionKind::Accepted);
    assert!(resized.effects.is_empty());
    assert!(resized.diagnostics.is_empty());
    assert_eq!(
        subscriptions(&app).len(),
        1,
        "the animated tab keeps its frame subscription"
    );

    let quit = update(&mut app, key(KeyCode::Char('q'), KeyModifiers::CONTROL));
    assert!(!app.running);
    assert_eq!(quit.kind, TransitionKind::Accepted);
    assert!(quit.invalidation.should_redraw);
    assert!(
        subscriptions(&app).is_empty(),
        "a quit leaves nothing to subscribe to"
    );
}

#[test]
fn draw_stays_inside_the_model_viewport_instead_of_the_frame_area() {
    let mut app = crate::App::new();
    let backend = ratatui::backend::TestBackend::new(60, 12);
    let mut terminal = ratatui::Terminal::new(backend).expect("test backend");

    terminal
        .draw(|frame| {
            let _candidate = crate::draw(frame, &mut app);
        })
        .expect("an empty model viewport renders");

    let buffer = terminal.backend().buffer();
    let mut drawn = String::new();
    for row in 0..buffer.area.height {
        for column in 0..buffer.area.width {
            if let Some(cell) = buffer.cell(ratatui::layout::Position::new(column, row)) {
                drawn.push_str(cell.symbol());
            }
        }
    }
    assert_eq!(
        drawn.trim(),
        "",
        "a model viewport of zero cells must leave the frame untouched"
    );
}

#[test]
fn resize_reduces_to_the_exact_viewport_the_model_owns() {
    let mut app = crate::App::new();
    assert_eq!(app.viewport, ratcore::viewport::Viewport::default());

    let grown = update(
        &mut app,
        Message::Resize {
            columns: 132,
            rows: 43,
        },
    );
    assert_eq!(app.viewport, ratcore::viewport::Viewport::new(132, 43));
    assert_eq!(grown.invalidation, Invalidation::redraw());

    update(
        &mut app,
        Message::Resize {
            columns: 1,
            rows: 1,
        },
    );
    assert_eq!(
        app.viewport,
        ratcore::viewport::Viewport::new(1, 1),
        "a shrink must be accepted exactly, including a one-cell viewport"
    );

    let collapsed = update(
        &mut app,
        Message::Resize {
            columns: 0,
            rows: 0,
        },
    );
    assert_eq!(app.viewport, ratcore::viewport::Viewport::default());
    assert!(collapsed.invalidation.should_redraw);
}

/// Fields a rejected message must leave exactly as it found them.
fn model_projection(app: &crate::App) -> (bool, u64, usize, usize, ratcore::viewport::Viewport) {
    (
        app.running,
        app.tick,
        app.focus,
        app.tab_bar.active_index(),
        app.viewport,
    )
}

#[test]
fn input_that_routes_to_no_target_is_rejected_without_touching_the_model() {
    let mut app = crate::App::new();
    let before = model_projection(&app);

    // No draw has committed a surface, so a click has no geometry to route through.
    let transition = update(
        &mut app,
        Message::Input {
            input: Input::Pointer(PointerInput::PrimaryDown { column: 3, row: 3 }),
            observed_at: std::time::Instant::now(),
        },
    );

    assert_eq!(
        transition.invalidation,
        Invalidation::none(),
        "an unroutable click must not request a redraw"
    );
    assert_eq!(transition.kind, TransitionKind::Rejected);
    assert_eq!(transition.diagnostics[0].code, DiagnosticCode::IgnoredInput);
    assert!(transition.effects.is_empty());
    assert_eq!(model_projection(&app), before);
}

#[test]
fn a_lost_animation_timer_subscription_requests_work_again() {
    let mut app = crate::App::new();
    let timer = WorkId::try_new("subscription.animation-timer").expect("valid work id");

    let closed = update(
        &mut app,
        Message::EffectOutcome(WorkOutcome::SourceClosed { id: timer.clone() }),
    );
    assert_eq!(closed.kind, TransitionKind::Accepted);
    assert_eq!(
        closed.effects,
        vec![WorkRequest {
            id: timer.clone(),
            class: WorkClass::Subscription,
        }],
        "a closed animation timer must be requested again"
    );

    // The draw effect is runtime-owned: its outcomes never request work.
    let draw = WorkId::try_new("effect.terminal-draw").expect("valid work id");
    for outcome in [
        WorkOutcome::Failed {
            id: draw.clone(),
            code: FailureCode::Execution,
        },
        WorkOutcome::SourceClosed { id: draw },
    ] {
        let transition = update(&mut app, Message::EffectOutcome(outcome));
        assert!(
            transition.effects.is_empty(),
            "the draw effect must not be re-requested by the app"
        );
    }
}

#[test]
fn elapsed_timer_input_advances_animation_and_requests_next_frame() {
    let mut app = crate::App::new();
    observe_motion(&mut app);
    let initial_progress = app.progress;

    let transition = update(
        &mut app,
        Message::TimerElapsed {
            elapsed: FRAME_INTERVAL,
            observed_at: std::time::Instant::now(),
        },
    );

    assert_eq!(app.tick, 1);
    assert!(app.progress > initial_progress);
    assert_eq!(transition.invalidation, Invalidation::redraw());
    assert_eq!(
        subscriptions(&app).len(),
        1,
        "the animation timer stays subscribed across frames"
    );
}

#[test]
fn leaving_the_animated_tab_drops_the_timer_subscription() {
    let mut app = crate::App::new();
    observe_motion(&mut app);
    assert_eq!(subscriptions(&app).len(), 1);

    let left = update(&mut app, key(KeyCode::Right, KeyModifiers::CONTROL));
    assert!(!app.has_active_animation());
    assert!(left.invalidation.should_redraw);
    assert!(
        subscriptions(&app).is_empty(),
        "a static tab declares no frames"
    );

    let returned = update(&mut app, key(KeyCode::Left, KeyModifiers::CONTROL));
    assert!(app.has_active_animation());
    assert!(returned.invalidation.should_redraw);
    assert_eq!(subscriptions(&app).len(), 1);
}

#[test]
fn a_static_tab_declares_no_frame_subscription() {
    let mut app = crate::App::new();
    observe_motion(&mut app);
    app.switch_tab(1);

    let transition = update(
        &mut app,
        Message::TimerElapsed {
            elapsed: FRAME_INTERVAL,
            observed_at: std::time::Instant::now(),
        },
    );

    assert!(transition.invalidation.should_redraw);
    assert!(subscriptions(&app).is_empty());
}

#[test]
fn notification_expiry_uses_supplied_time() {
    let mut app = crate::App::new();
    let created = std::time::Instant::now();
    update(
        &mut app,
        key_at(KeyCode::Char('n'), KeyModifiers::empty(), created),
    );
    assert_eq!(app.notifications.len(), 1);

    update(
        &mut app,
        Message::TimerElapsed {
            elapsed: FRAME_INTERVAL,
            observed_at: created + std::time::Duration::from_secs(4),
        },
    );

    assert!(app.notifications.is_empty());
}

#[test]
fn a_pending_notification_keeps_the_timer_running_on_tabs_without_animation() {
    let mut app = crate::App::new();
    observe_motion(&mut app);
    let created = app.notification_epoch;
    update(
        &mut app,
        key_at(KeyCode::Char('n'), KeyModifiers::empty(), created),
    );
    assert_eq!(app.notifications.len(), 1);

    // Toasts are drawn on every tab, so they must keep expiring after the animated tab is left.
    let left = update(
        &mut app,
        key_at(KeyCode::Right, KeyModifiers::CONTROL, created),
    );
    assert!(!app.has_active_animation());
    assert_eq!(app.notifications.len(), 1);
    assert!(left.invalidation.should_redraw);
    assert_eq!(
        subscriptions(&app).len(),
        1,
        "a pending toast still needs frames on a static tab"
    );

    // Once the toast has expired there is nothing left to tick for.
    let expired = update(
        &mut app,
        Message::TimerElapsed {
            elapsed: FRAME_INTERVAL,
            observed_at: created + std::time::Duration::from_secs(4),
        },
    );
    assert!(app.notifications.is_empty());
    assert!(expired.invalidation.should_redraw);
    assert!(subscriptions(&app).is_empty());
}

#[test]
fn subscription_and_effect_outcomes_are_typed_and_do_not_mutate_app() {
    let mut app = crate::App::new();
    let initial_tick = app.tick;
    let subscription_id = WorkId::try_new("subscription.fixture").expect("valid id");
    let effect_id = WorkId::try_new("effect.fixture").expect("valid id");

    let subscription = update(
        &mut app,
        Message::SubscriptionItem {
            id: subscription_id.clone(),
            sequence: 7,
        },
    );
    let completed = update(
        &mut app,
        Message::EffectOutcome(WorkOutcome::Completed {
            id: effect_id.clone(),
        }),
    );

    assert_eq!(app.tick, initial_tick);
    assert_eq!(
        subscription.diagnostics,
        vec![Diagnostic {
            code: DiagnosticCode::SubscriptionDelivered,
            subject: Some(subscription_id),
        }]
    );
    assert_eq!(subscription.invalidation, Invalidation::none());
    assert_eq!(
        completed.diagnostics,
        vec![Diagnostic {
            code: DiagnosticCode::WorkCompleted,
            subject: Some(effect_id),
        }]
    );
    assert_eq!(completed.invalidation, Invalidation::none());
}

struct ShowcaseTestAdapter {
    app: crate::App,
}

impl rat_test_kit::ApplicationAdapter for ShowcaseTestAdapter {
    type Message = Message;

    fn deliver(
        &mut self,
        input: rat_test_kit::DriverInput<Self::Message>,
    ) -> Result<rat_test_kit::StepObservation, rat_test_kit::FactId> {
        let message = match input {
            rat_test_kit::DriverInput::Message(message) => message,
            rat_test_kit::DriverInput::LogicalInput(input) => match input.action.as_str() {
                "showcase.next-tab" => key(KeyCode::Right, KeyModifiers::CONTROL),
                "showcase.quit" => key(KeyCode::Char('q'), KeyModifiers::CONTROL),
                _ => Message::UnsupportedInput(InputDiagnostic {
                    code: InputDiagnosticCode::UnsupportedKey,
                }),
            },
            rat_test_kit::DriverInput::Resize { columns, rows } => {
                Message::Resize { columns, rows }
            }
            rat_test_kit::DriverInput::Tick { sequence } => Message::TimerElapsed {
                elapsed: FRAME_INTERVAL.saturating_mul(u32::try_from(sequence).unwrap_or(u32::MAX)),
                observed_at: std::time::Instant::now(),
            },
            rat_test_kit::DriverInput::Quit => key(KeyCode::Char('q'), KeyModifiers::CONTROL),
            rat_test_kit::DriverInput::EffectOutcome { .. }
            | rat_test_kit::DriverInput::SourceClosed { .. } => Message::IgnoredInput,
        };
        let transition = update(&mut self.app, message);
        let mut facts = vec![
            test_fact(
                rat_test_kit::FactClass::State,
                "showcase.running",
                if self.app.running { "true" } else { "false" },
            ),
            test_fact(
                rat_test_kit::FactClass::State,
                "showcase.tab",
                &self.app.tab_bar.active_index().to_string(),
            ),
            test_fact(
                rat_test_kit::FactClass::Invalidation,
                "showcase.redraw",
                if transition.invalidation.should_redraw {
                    "true"
                } else {
                    "false"
                },
            ),
        ];
        facts.extend(transition.diagnostics.into_iter().map(|diagnostic| {
            test_fact(
                rat_test_kit::FactClass::Diagnostic,
                match diagnostic.code {
                    DiagnosticCode::IgnoredInput => "showcase.ignored",
                    DiagnosticCode::SubscriptionDelivered => "showcase.subscription",
                    DiagnosticCode::WorkCompleted => "showcase.work-completed",
                    DiagnosticCode::WorkFailed => "showcase.work-failed",
                    DiagnosticCode::WorkCancelled => "showcase.work-cancelled",
                    DiagnosticCode::WorkReplaced => "showcase.work-replaced",
                    DiagnosticCode::SourceClosed => "showcase.source-closed",
                    DiagnosticCode::UnsupportedInput => "showcase.unsupported",
                    DiagnosticCode::SurfaceCommitRejected => "showcase.surface-commit-rejected",
                },
                "present",
            )
        }));
        rat_test_kit::StepObservation::try_new(facts).map_err(|code| {
            rat_test_kit::FactId::try_new(code).expect("stable test adapter diagnostic")
        })
    }
}

fn test_fact(class: rat_test_kit::FactClass, id: &str, value: &str) -> rat_test_kit::Fact {
    rat_test_kit::Fact::try_new(class, id, value).expect("showcase test fact")
}

fn test_input(action: &str) -> rat_test_kit::DriverInput<Message> {
    rat_test_kit::DriverInput::LogicalInput(
        rat_test_kit::LogicalInput::try_new(action).expect("showcase logical input"),
    )
}

#[test]
fn consumer_test_kit_drives_accepted_showcase_flow() {
    let adapter = ShowcaseTestAdapter {
        app: crate::App::new(),
    };
    let mut driver =
        rat_test_kit::Driver::try_new("showcase.accepted", adapter, 4).expect("driver");
    driver
        .step(test_input("showcase.next-tab"))
        .expect("next tab");
    driver
        .step(rat_test_kit::DriverInput::Resize {
            columns: 120,
            rows: 40,
        })
        .expect("resize");
    driver.step(test_input("showcase.quit")).expect("quit");
    driver
        .assert_fact(
            0,
            &test_fact(rat_test_kit::FactClass::State, "showcase.tab", "1"),
        )
        .expect("tab changed");
    driver
        .assert_fact(
            2,
            &test_fact(rat_test_kit::FactClass::State, "showcase.running", "false"),
        )
        .expect("quit accepted");

    let mut adapter = driver.into_adapter();
    let backend = ratatui::backend::TestBackend::new(80, 24);
    let mut terminal = ratatui::Terminal::new(backend).expect("test backend");
    terminal
        .draw(|frame| {
            let _candidate = crate::draw(frame, &mut adapter.app);
        })
        .expect("showcase render");
    let buffer = terminal.backend().buffer();
    let lines = (0..buffer.area.height)
        .map(|row| {
            (0..buffer.area.width)
                .filter_map(|column| {
                    buffer
                        .cell(ratatui::layout::Position::new(column, row))
                        .map(|cell| cell.symbol())
                })
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect();
    let snapshot = rat_test_kit::Snapshot::try_new(
        "showcase.cells",
        rat_test_kit::SnapshotRole::RatatuiCells,
        lines,
    )
    .expect("bounded Ratatui cell snapshot");
    assert!(snapshot.lines().iter().any(|line| !line.is_empty()));
}

#[test]
fn consumer_test_kit_reports_rejected_showcase_flow_without_mutation() {
    let adapter = ShowcaseTestAdapter {
        app: crate::App::new(),
    };
    let mut driver =
        rat_test_kit::Driver::try_new("showcase.rejected", adapter, 2).expect("driver");
    driver
        .step(test_input("showcase.unsupported-action"))
        .expect("typed rejection");
    driver
        .assert_fact(
            0,
            &test_fact(
                rat_test_kit::FactClass::Diagnostic,
                "showcase.unsupported",
                "present",
            ),
        )
        .expect("diagnostic");
    driver
        .assert_fact(
            0,
            &test_fact(rat_test_kit::FactClass::State, "showcase.tab", "0"),
        )
        .expect("state preserved");
}

#[test]
fn a_reduced_motion_fact_stops_the_animation_subscription() {
    let mut app = crate::App::new();
    app.motion = ratcore::animation_parity::AnimationMotionPreference::FullMotion;
    assert!(app.has_active_animation());
    assert_eq!(
        subscriptions(&app).len(),
        2,
        "the unobserved motion source and the frame timer are both declared"
    );

    let transition = update(
        &mut app,
        Message::MotionPreference(
            ratcore::animation_parity::AnimationMotionPreference::ReducedMotion,
        ),
    );

    assert_eq!(transition.kind, TransitionKind::Accepted);
    assert!(transition.invalidation.should_redraw);
    assert!(!app.has_active_animation());
    assert!(
        subscriptions(&app).is_empty(),
        "reduced motion must drop the frame timer after the one-shot source is observed"
    );
}
