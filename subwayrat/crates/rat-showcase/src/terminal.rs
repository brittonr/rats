//! Crossterm lifecycle, physical-event normalization, and event-loop shell.

#[path = "terminal/guard.rs"]
mod guard;
#[path = "terminal/input.rs"]
mod input;

const DELIVERY_CAPACITY: usize = 16;

type Tui = ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>;

pub(crate) fn run_interactive() -> std::io::Result<()> {
    let mut lifecycle = guard::LifecycleGuard::new(guard::CrosstermOps);
    let setup = acquire_terminal(&mut lifecycle);
    let primary = match setup {
        Ok(()) => run_with_terminal(),
        Err(error) => Err(error),
    };
    let cleanup = lifecycle.cleanup();
    guard::finish_run(primary, cleanup)
}

fn acquire_terminal<O: guard::LifecycleOps>(
    lifecycle: &mut guard::LifecycleGuard<O>,
) -> std::io::Result<()> {
    lifecycle.acquire_raw_mode()?;
    lifecycle.acquire_alternate_screen()?;
    lifecycle.acquire_hidden_cursor()?;
    lifecycle.acquire_mouse_capture()
}

fn run_with_terminal() -> std::io::Result<()> {
    let backend = ratatui::backend::CrosstermBackend::new(std::io::stdout());
    let mut tui = ratatui::Terminal::new(backend)?;
    let mut app = crate::App::new();
    crate::init_tiler(&mut app);
    observe_initial_viewport(&tui, &mut app)?;
    run_loop(&mut tui, &mut app)
}

/// Reports the terminal extent as the first resize message so the model owns a
/// viewport before the first draw.
fn observe_initial_viewport(tui: &Tui, app: &mut crate::App) -> std::io::Result<()> {
    let size = tui.size()?;
    let transition = crate::application::update(
        app,
        crate::application::Message::Resize {
            columns: size.width,
            rows: size.height,
        },
    );
    debug_assert!(transition.invalidation.should_redraw);
    Ok(())
}

fn run_loop(tui: &mut Tui, app: &mut crate::App) -> std::io::Result<()> {
    debug_assert!(!crate::application::FRAME_INTERVAL.is_zero());
    debug_assert!(!crate::tab_shell::TAB_REGISTRY.is_empty());
    let started_at = std::time::Instant::now();
    let mut timing = LoopTiming::new(app.needs_ticks(), started_at);
    let mut registry = crate::application::WorkRegistry::default();
    let capacity = std::num::NonZeroUsize::new(DELIVERY_CAPACITY).expect("positive capacity");
    let mut deliveries = crate::application::DeliveryQueue::new(capacity);
    let timer_id = work_id(crate::application::ANIMATION_TIMER_SUBSCRIPTION)?;
    let draw_id = work_id(crate::application::TERMINAL_DRAW_EFFECT)?;
    let primary = drive_loop(
        tui,
        app,
        &mut timing,
        &mut registry,
        &mut deliveries,
        &timer_id,
        &draw_id,
    );
    let shutdown = shutdown_work(app, &mut timing, &mut registry, &mut deliveries);
    debug_assert_eq!(registry.active_count(), 0);
    primary.and(shutdown)
}

fn drive_loop(
    tui: &mut Tui,
    app: &mut crate::App,
    timing: &mut LoopTiming,
    registry: &mut crate::application::WorkRegistry,
    deliveries: &mut crate::application::DeliveryQueue,
    timer_id: &crate::application::WorkId,
    draw_id: &crate::application::WorkId,
) -> std::io::Result<()> {
    start_work(
        registry,
        deliveries,
        crate::application::WorkRequest {
            id: timer_id.clone(),
            class: crate::application::WorkClass::Subscription,
        },
    )?;
    let mut timer_sequence = 0_u64;

    while app.running {
        if timing.take_redraw() {
            start_work(
                registry,
                deliveries,
                crate::application::WorkRequest {
                    id: draw_id.clone(),
                    class: crate::application::WorkClass::Effect,
                },
            )?;
            if let Err(error) = tui.draw(|frame| crate::draw(frame, app)) {
                // A failed draw leaves the candidate uncommitted and the
                // last good surface routable.
                app.interaction.discard_failed_draw();
                if let Ok(outcome) =
                    registry.fail(draw_id, crate::application::FailureCode::Execution)
                {
                    let _ = observe_outcome(app, timing, registry, deliveries, outcome);
                }
                return Err(error);
            }
            // The draw succeeded: commit the candidate surface built during
            // that pass. An invalid candidate is rejected and the previous
            // surface remains committed and routable.
            if let crate::interaction_surface::CommitOutcome::Rejected(diagnostics) =
                app.interaction.commit_successful_draw()
                && !diagnostics.is_empty()
            {
                timing.record_diagnostic(crate::application::Diagnostic {
                    code: crate::application::DiagnosticCode::SurfaceCommitRejected,
                    subject: None,
                });
            }
            let completed = registry
                .complete(draw_id)
                .map_err(|_| std::io::Error::other("draw effect ownership was lost"))?;
            enqueue(deliveries, completed)?;
        }
        drain_deliveries(app, timing, registry, deliveries)?;
        let message = match next_message(timing) {
            Ok(message) => message,
            Err(error) => {
                if let Ok(outcome) = registry.source_closed(timer_id) {
                    let _ = observe_outcome(app, timing, registry, deliveries, outcome);
                }
                return Err(error);
            }
        };
        if matches!(message, crate::application::Message::TimerElapsed { .. }) {
            timer_sequence = timer_sequence.saturating_add(1);
            let subscription = crate::application::update(
                app,
                crate::application::Message::SubscriptionItem {
                    id: timer_id.clone(),
                    sequence: timer_sequence,
                },
            );
            apply_transition(subscription, timing, registry, deliveries)?;
        }
        let transition = crate::application::update(app, message);
        apply_transition(transition, timing, registry, deliveries)?;
    }

    if let Ok(outcome) = registry.cancel(timer_id) {
        observe_outcome(app, timing, registry, deliveries, outcome)?;
    }
    Ok(())
}

fn work_id(value: &str) -> std::io::Result<crate::application::WorkId> {
    crate::application::WorkId::try_new(value)
        .map_err(|error| std::io::Error::other(format!("invalid runtime work ID: {error:?}")))
}

fn apply_transition(
    transition: crate::application::Transition,
    timing: &mut LoopTiming,
    registry: &mut crate::application::WorkRegistry,
    deliveries: &mut crate::application::DeliveryQueue,
) -> std::io::Result<()> {
    for request in transition.effects {
        start_work(registry, deliveries, request)?;
    }
    for diagnostic in transition.diagnostics {
        timing.record_diagnostic(diagnostic);
    }
    timing.apply(transition.invalidation, std::time::Instant::now());
    Ok(())
}

fn start_work(
    registry: &mut crate::application::WorkRegistry,
    deliveries: &mut crate::application::DeliveryQueue,
    request: crate::application::WorkRequest,
) -> std::io::Result<()> {
    let replaced = registry
        .start(request)
        .map_err(|_| std::io::Error::other("runtime work capacity was exceeded"))?;
    if let Some(outcome) = replaced {
        enqueue(deliveries, outcome)?;
    }
    Ok(())
}

fn enqueue(
    deliveries: &mut crate::application::DeliveryQueue,
    outcome: crate::application::WorkOutcome,
) -> std::io::Result<()> {
    deliveries.push(outcome).map_err(|pressure| {
        std::io::Error::other(format!(
            "runtime delivery capacity {} was exceeded",
            pressure.capacity
        ))
    })?;
    debug_assert!(deliveries.len() <= DELIVERY_CAPACITY);
    Ok(())
}

fn drain_deliveries(
    app: &mut crate::App,
    timing: &mut LoopTiming,
    registry: &mut crate::application::WorkRegistry,
    deliveries: &mut crate::application::DeliveryQueue,
) -> std::io::Result<()> {
    while let Some(outcome) = deliveries.pop() {
        debug_assert!(!outcome.id().as_str().is_empty());
        observe_outcome(app, timing, registry, deliveries, outcome)?;
    }
    Ok(())
}

fn observe_outcome(
    app: &mut crate::App,
    timing: &mut LoopTiming,
    registry: &mut crate::application::WorkRegistry,
    deliveries: &mut crate::application::DeliveryQueue,
    outcome: crate::application::WorkOutcome,
) -> std::io::Result<()> {
    let transition =
        crate::application::update(app, crate::application::Message::EffectOutcome(outcome));
    apply_transition(transition, timing, registry, deliveries)
}

fn shutdown_work(
    app: &mut crate::App,
    timing: &mut LoopTiming,
    registry: &mut crate::application::WorkRegistry,
    deliveries: &mut crate::application::DeliveryQueue,
) -> std::io::Result<()> {
    for outcome in registry.cancel_for_quit() {
        // Quit is in progress: an unstartable re-request cannot become new work.
        let _ = observe_outcome(app, timing, registry, deliveries, outcome);
    }
    Ok(())
}

fn next_message(timing: &LoopTiming) -> std::io::Result<crate::application::Message> {
    let Some(deadline) = timing.timer_deadline else {
        let event = crossterm::event::read()?;
        return Ok(input::normalize_event(event, std::time::Instant::now()));
    };
    let wait = deadline.saturating_duration_since(std::time::Instant::now());
    if crossterm::event::poll(wait)? {
        let event = crossterm::event::read()?;
        return Ok(input::normalize_event(event, std::time::Instant::now()));
    }
    let observed_at = std::time::Instant::now();
    Ok(crate::application::Message::TimerElapsed {
        elapsed: observed_at.saturating_duration_since(timing.timer_started),
        observed_at,
    })
}

struct LoopTiming {
    should_redraw: bool,
    timer_deadline: Option<std::time::Instant>,
    timer_started: std::time::Instant,
    latest_diagnostic: Option<crate::application::Diagnostic>,
}

impl LoopTiming {
    fn new(is_animation_active: bool, now: std::time::Instant) -> Self {
        Self {
            should_redraw: true,
            timer_deadline: if is_animation_active {
                now.checked_add(crate::application::FRAME_INTERVAL)
            } else {
                None
            },
            timer_started: now,
            latest_diagnostic: None,
        }
    }

    fn record_diagnostic(&mut self, diagnostic: crate::application::Diagnostic) {
        self.latest_diagnostic = Some(diagnostic);
    }

    fn take_redraw(&mut self) -> bool {
        std::mem::take(&mut self.should_redraw)
    }

    fn apply(&mut self, invalidation: crate::application::Invalidation, now: std::time::Instant) {
        self.should_redraw |= invalidation.should_redraw;
        match invalidation.timer {
            crate::application::TimerSchedule::Keep => {}
            crate::application::TimerSchedule::After(delay) => {
                self.timer_started = now;
                self.timer_deadline = now.checked_add(delay);
            }
            crate::application::TimerSchedule::Cancel => self.timer_deadline = None,
        }
    }
}

#[cfg(test)]
#[path = "terminal/tests.rs"]
mod tests;
