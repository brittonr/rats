use super::*;

#[test]
fn invalidation_controls_redraw_and_animation_deadline() {
    let now = std::time::Instant::now();
    let mut timing = LoopTiming::new(false, now);
    assert!(timing.take_redraw());
    assert!(!timing.take_redraw());
    assert!(timing.timer_deadline.is_none());

    timing.apply(
        crate::application::Invalidation {
            should_redraw: false,
            timer: crate::application::TimerSchedule::Keep,
        },
        now,
    );
    assert!(!timing.take_redraw());
    assert!(timing.timer_deadline.is_none());

    timing.apply(
        crate::application::Invalidation {
            should_redraw: true,
            timer: crate::application::TimerSchedule::After(crate::application::FRAME_INTERVAL),
        },
        now,
    );
    assert!(timing.take_redraw());
    assert_eq!(
        timing.timer_deadline,
        now.checked_add(crate::application::FRAME_INTERVAL)
    );

    timing.apply(
        crate::application::Invalidation {
            should_redraw: false,
            timer: crate::application::TimerSchedule::Cancel,
        },
        now,
    );
    assert!(timing.timer_deadline.is_none());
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
