use super::*;

fn key(code: KeyCode, modifiers: KeyModifiers) -> Message {
    key_at(code, modifiers, std::time::Instant::now())
}

fn key_at(code: KeyCode, modifiers: KeyModifiers, observed_at: std::time::Instant) -> Message {
    Message::Input {
        input: Input::Key(KeyInput { code, modifiers }),
        observed_at,
    }
}

#[test]
fn typed_messages_accept_preserve_and_ignore_without_terminal_setup() {
    let mut app = crate::App::new();
    let initial_tick = app.tick;

    let ignored = update(&mut app, Message::IgnoredInput);
    assert_eq!(app.tick, initial_tick);
    assert_eq!(ignored.invalidation, Invalidation::none());
    assert!(ignored.effects.is_empty());
    assert_eq!(ignored.diagnostics[0].code, DiagnosticCode::IgnoredInput);

    let resized = update(
        &mut app,
        Message::Resize {
            columns: 120,
            rows: 40,
        },
    );
    assert!(resized.invalidation.should_redraw);
    assert_eq!(resized.invalidation.timer, TimerSchedule::Keep);
    assert!(resized.effects.is_empty());
    assert!(resized.diagnostics.is_empty());

    let quit = update(&mut app, key(KeyCode::Char('q'), KeyModifiers::CONTROL));
    assert!(!app.running);
    assert!(quit.invalidation.should_redraw);
    assert_eq!(quit.invalidation.timer, TimerSchedule::Cancel);
}

#[test]
fn elapsed_timer_input_advances_animation_and_requests_next_frame() {
    let mut app = crate::App::new();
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
    assert_eq!(
        transition.invalidation,
        Invalidation::redraw(TimerSchedule::After(FRAME_INTERVAL))
    );
}

#[test]
fn leaving_animated_tab_cancels_timer_and_returning_restarts_it() {
    let mut app = crate::App::new();

    let left = update(&mut app, key(KeyCode::Right, KeyModifiers::CONTROL));
    assert!(!app.has_active_animation());
    assert_eq!(left.invalidation.timer, TimerSchedule::Cancel);

    let returned = update(&mut app, key(KeyCode::Left, KeyModifiers::CONTROL));
    assert!(app.has_active_animation());
    assert_eq!(
        returned.invalidation.timer,
        TimerSchedule::After(FRAME_INTERVAL)
    );
}

#[test]
fn completed_animation_does_not_schedule_idle_ticks() {
    let mut app = crate::App::new();
    app.switch_tab(1);

    let transition = update(
        &mut app,
        Message::TimerElapsed {
            elapsed: FRAME_INTERVAL,
            observed_at: std::time::Instant::now(),
        },
    );

    assert!(transition.invalidation.should_redraw);
    assert_eq!(transition.invalidation.timer, TimerSchedule::Cancel);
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
