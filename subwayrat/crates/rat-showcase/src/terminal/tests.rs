use super::*;

#[test]
fn redraw_and_the_frame_deadline_follow_the_model() {
    let now = std::time::Instant::now();
    let mut timing = LoopTiming::new(false, now);
    assert!(timing.take_redraw());
    assert!(!timing.take_redraw());
    assert!(timing.timer_deadline.is_none());

    timing.apply(crate::application::Invalidation {
        should_redraw: false,
    });
    assert!(!timing.take_redraw());
    assert!(timing.timer_deadline.is_none());

    timing.apply(crate::application::Invalidation {
        should_redraw: true,
    });
    assert!(timing.take_redraw());

    // A declared frame subscription sets the deadline; dropping it clears it.
    timing.schedule_timer(true, now);
    assert_eq!(
        timing.timer_deadline,
        now.checked_add(crate::application::FRAME_INTERVAL)
    );
    timing.schedule_timer(false, now);
    assert!(timing.timer_deadline.is_none());
}

#[test]
fn queued_input_is_batched_and_does_not_postpone_the_frame_deadline() {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;

    let now = std::time::Instant::now();
    let mut timing = LoopTiming::new(true, now);
    let deadline = timing.timer_deadline;
    let queue: Rc<RefCell<VecDeque<crossterm::event::Event>>> = Rc::new(RefCell::new(
        (0..6)
            .map(|_| {
                crossterm::event::Event::Key(crossterm::event::KeyEvent::new(
                    crossterm::event::KeyCode::Char('j'),
                    crossterm::event::KeyModifiers::NONE,
                ))
            })
            .collect(),
    ));
    let mut ticks = 0_u64;
    let events = input::drain_ready_events(
        |_| Ok(!queue.borrow().is_empty()),
        || Ok(queue.borrow_mut().pop_front().expect("queued event")),
        || {
            ticks = ticks.saturating_add(5);
            now + std::time::Duration::from_millis(ticks)
        },
        crate::application::FRAME_INTERVAL,
        input::MAX_COALESCED_EVENTS,
    )
    .expect("drain");
    assert_eq!(events.len(), 6);
    assert!(events.len() > 1, "queued events share one logical batch");

    // Continuous input keeps the same absolute deadline instead of resetting it.
    timing.schedule_timer(true, now + std::time::Duration::from_millis(5));
    assert_eq!(timing.timer_deadline, deadline);
    timing.timer_fired(now + crate::application::FRAME_INTERVAL);
    assert_eq!(
        timing.timer_deadline,
        Some(now + crate::application::FRAME_INTERVAL * 2)
    );

    // One invalidation is observed once after a batch, not once per event.
    timing.apply(crate::application::Invalidation {
        should_redraw: true,
    });
    assert!(timing.take_redraw());
    assert!(!timing.take_redraw());
}

#[test]
fn effect_outcome_diagnostic_remains_observable_in_the_shell() {
    let now = std::time::Instant::now();
    let mut timing = LoopTiming::new(false, now);
    let mut app = crate::App::new();
    let mut registry = crate::application::WorkRegistry::default();
    let capacity = std::num::NonZeroUsize::new(DELIVERY_CAPACITY).expect("positive capacity");
    let mut deliveries = crate::application::DeliveryQueue::new(capacity);
    let id = crate::application::WorkId::try_new("effect.fixture").expect("valid work id");
    assert!(timing.take_redraw());

    observe_outcome(
        &mut app,
        &mut timing,
        &mut registry,
        &mut deliveries,
        crate::application::WorkOutcome::Failed {
            id: id.clone(),
            code: crate::application::FailureCode::Execution,
        },
    )
    .expect("the fixture outcome starts no work");

    assert_eq!(
        timing.latest_diagnostic,
        Some(crate::application::Diagnostic {
            code: crate::application::DiagnosticCode::WorkFailed,
            subject: Some(id),
        })
    );
    assert!(!timing.take_redraw());
}

#[test]
fn observed_outcome_effects_start_work() {
    let now = std::time::Instant::now();
    let mut timing = LoopTiming::new(false, now);
    let mut app = crate::App::new();
    let mut registry = crate::application::WorkRegistry::default();
    let capacity = std::num::NonZeroUsize::new(DELIVERY_CAPACITY).expect("positive capacity");
    let mut deliveries = crate::application::DeliveryQueue::new(capacity);
    let timer = work_id(crate::application::ANIMATION_TIMER_SUBSCRIPTION).expect("valid work id");

    observe_outcome(
        &mut app,
        &mut timing,
        &mut registry,
        &mut deliveries,
        crate::application::WorkOutcome::SourceClosed { id: timer },
    )
    .expect("the re-requested subscription starts");

    assert_eq!(
        registry.active_count(),
        1,
        "an outcome that requests work must start that work"
    );
    assert_eq!(deliveries.len(), 0);
}

#[test]
fn the_frame_subscription_follows_the_model_projection() {
    let mut app = crate::App::new();
    let mut registry = crate::application::WorkRegistry::default();
    let capacity = std::num::NonZeroUsize::new(DELIVERY_CAPACITY).expect("positive capacity");
    let mut deliveries = crate::application::DeliveryQueue::new(capacity);
    let timer = work_id(crate::application::ANIMATION_TIMER_SUBSCRIPTION).expect("valid work id");

    // The animated Widgets tab declares a frame subscription.
    sync_subscriptions(&app, &mut registry, &mut deliveries).expect("sync");
    assert!(registry.is_active(&timer));
    assert_eq!(deliveries.len(), 0);

    // Syncing again changes nothing: the declaration is unchanged.
    sync_subscriptions(&app, &mut registry, &mut deliveries).expect("sync");
    assert!(registry.is_active(&timer));
    assert_eq!(deliveries.len(), 0);

    // A static tab drops the declaration; the cancellation is delivered.
    app.switch_tab(1);
    sync_subscriptions(&app, &mut registry, &mut deliveries).expect("sync");
    assert!(!registry.is_active(&timer));
    assert_eq!(
        deliveries.pop(),
        Some(crate::application::WorkOutcome::Cancelled { id: timer.clone() })
    );

    // Returning declares it again with no replacement outcome.
    app.switch_tab(0);
    sync_subscriptions(&app, &mut registry, &mut deliveries).expect("sync");
    assert!(registry.is_active(&timer));
    assert_eq!(deliveries.len(), 0);
}
