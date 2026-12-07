//! Crossterm lifecycle, physical-event normalization, and event-loop shell.

#[path = "terminal/guard.rs"]
mod guard;
#[path = "terminal/input.rs"]
mod input;

const DELIVERY_CAPACITY: usize = 16;
const OUTPUT_BUFFER_BYTES: usize = 64 * 1024;

type Tui =
    ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::BufWriter<std::io::Stdout>>>;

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
    let output =
        std::io::BufWriter::with_capacity(OUTPUT_BUFFER_BYTES, std::io::stdout());
    let backend = ratatui::backend::CrosstermBackend::new(output);
    let mut tui = ratatui::Terminal::new(backend)?;
    let mut app = crate::App::new();
    crate::init_tiler(&mut app);
    observe_initial_viewport(&tui, &mut app)?;
    let primary = run_loop(&mut tui, &mut app);
    let flush = tui.flush();
    primary.and(flush)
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
    let mut timer_sequence = 0_u64;

    while app.running {
        // The one-shot motion preference is a declared subscription source: the
        // runtime observes the launching environment once and delivers it as a
        // message before the registry starts any other declared work.
        if !app.motion_observed {
            let preference = crate::observed_motion_preference();
            let transition = crate::application::update(
                app,
                crate::application::Message::MotionPreference(preference),
            );
            timing.apply(transition.invalidation);
        }
        // Subscriptions are a projection of the model: start what it declares
        // and cancel what it dropped before any rendering or waiting.
        sync_subscriptions(app, registry, deliveries)?;
        if timing.take_redraw() {
            let draw = start_work(
                registry,
                deliveries,
                crate::application::WorkRequest {
                    id: draw_id.clone(),
                    class: crate::application::WorkClass::Effect,
                },
            )?;
            let mut drawn = None;
            if let Err(error) = tui.draw(|frame| drawn = Some(crate::draw(frame, app))) {
                // A failed draw never returns its candidate, so the last good
                // surface stays committed and routable.
                if let Ok(crate::application::Completion::Accepted(outcome)) =
                    registry.fail(&draw, crate::application::FailureCode::Execution)
                {
                    let _ = observe_outcome(app, timing, registry, deliveries, outcome);
                }
                return Err(error);
            }
            // The draw reserved the image rectangle; write one prepared page
            // through the application-owned backend only after the frame flush.
            #[cfg(feature = "typst")]
            crate::emit_typst_preview(app, tui.backend_mut())?;
            // The draw succeeded: commit the surface it returned. An invalid
            // candidate is rejected and the previous surface remains routable.
            debug_assert!(drawn.is_some(), "a successful draw returns its candidate");
            if let Some(candidate) = drawn {
                if let crate::interaction_surface::CommitOutcome::Rejected(diagnostics) =
                    app.interaction.commit(candidate)
                    && !diagnostics.is_empty()
                {
                    timing.record_diagnostic(crate::application::Diagnostic {
                        code: crate::application::DiagnosticCode::SurfaceCommitRejected,
                        subject: None,
                    });
                }
            }
            let completion = registry
                .complete(&draw)
                .map_err(|_| std::io::Error::other("draw effect ownership was lost"))?;
            let crate::application::Completion::Accepted(completed) = completion else {
                return Err(std::io::Error::other(
                    "draw effect generation was superseded",
                ));
            };
            enqueue(deliveries, completed)?;
        }
        drain_deliveries(app, timing, registry, deliveries)?;
        timing.schedule_timer(registry.is_active(timer_id), std::time::Instant::now());
        let messages = match next_messages(timing) {
            Ok(messages) => messages,
            Err(error) => {
                if let Some(ticket) = registry.ticket(timer_id)
                    && let Ok(crate::application::Completion::Accepted(outcome)) =
                        registry.source_closed(&ticket)
                {
                    let _ = observe_outcome(app, timing, registry, deliveries, outcome);
                }
                return Err(error);
            }
        };
        for message in messages {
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
                let transition = crate::application::update(app, message);
                apply_transition(transition, timing, registry, deliveries)?;
                timing.timer_fired(std::time::Instant::now());
            } else {
                let transition = crate::application::update(app, message);
                apply_transition(transition, timing, registry, deliveries)?;
            }
        }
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
    timing.apply(transition.invalidation);
    Ok(())
}

/// Starts subscriptions the model declares and cancels the ones it dropped.
fn sync_subscriptions(
    app: &crate::App,
    registry: &mut crate::application::WorkRegistry,
    deliveries: &mut crate::application::DeliveryQueue,
) -> std::io::Result<()> {
    let declared = crate::application::subscriptions(app);
    for ticket in registry.active_subscriptions() {
        if !declared
            .iter()
            .any(|subscription| subscription.id == ticket.id)
        {
            if let Ok(crate::application::Completion::Accepted(outcome)) = registry.cancel(&ticket)
            {
                enqueue(deliveries, outcome)?;
            }
        }
    }
    for subscription in declared {
        if registry.is_active(&subscription.id) {
            continue;
        }
        start_work(
            registry,
            deliveries,
            crate::application::WorkRequest {
                id: subscription.id,
                class: crate::application::WorkClass::Subscription,
            },
        )?;
    }
    Ok(())
}

fn start_work(
    registry: &mut crate::application::WorkRegistry,
    deliveries: &mut crate::application::DeliveryQueue,
    request: crate::application::WorkRequest,
) -> std::io::Result<crate::application::WorkTicket> {
    let start = registry
        .start(request)
        .map_err(|_| std::io::Error::other("runtime work capacity was exceeded"))?;
    if let Some(outcome) = start.replaced {
        enqueue(deliveries, outcome)?;
    }
    Ok(start.ticket)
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

/// Returns the first message plus any already-queued physical input, bounded
/// by one frame interval. A timer message is never mixed with input.
fn next_messages(timing: &LoopTiming) -> std::io::Result<Vec<crate::application::Message>> {
    let first = next_message(timing)?;
    if matches!(first, crate::application::Message::TimerElapsed { .. }) {
        return Ok(vec![first]);
    }
    let events = input::drain_ready_events(
        crossterm::event::poll,
        crossterm::event::read,
        std::time::Instant::now,
        crate::application::FRAME_INTERVAL,
        input::MAX_COALESCED_EVENTS,
    )?;
    let mut messages = Vec::with_capacity(events.len().saturating_add(1));
    messages.push(first);
    for event in events {
        messages.push(input::normalize_event(event, std::time::Instant::now()));
    }
    Ok(messages)
}

struct LoopTiming {
    should_redraw: bool,
    timer_deadline: Option<std::time::Instant>,
    timer_started: std::time::Instant,
    latest_diagnostic: Option<crate::application::Diagnostic>,
}

impl LoopTiming {
    fn new(timer_subscribed: bool, now: std::time::Instant) -> Self {
        Self {
            should_redraw: true,
            timer_deadline: if timer_subscribed {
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

    fn apply(&mut self, invalidation: crate::application::Invalidation) {
        self.should_redraw |= invalidation.should_redraw;
    }

    /// The frame deadline follows the declared subscriptions: a due frame exists
    /// exactly while the model keeps the animation-timer subscription.
    fn schedule_timer(&mut self, subscribed: bool, now: std::time::Instant) {
        if subscribed {
            if self.timer_deadline.is_none() {
                self.timer_started = now;
                self.timer_deadline = now.checked_add(crate::application::FRAME_INTERVAL);
            }
        } else {
            self.timer_deadline = None;
        }
    }

    /// Starts the next frame interval after a timer message fired.
    fn timer_fired(&mut self, now: std::time::Instant) {
        self.timer_started = now;
        self.timer_deadline = now.checked_add(crate::application::FRAME_INTERVAL);
    }
}

#[cfg(test)]
#[path = "terminal/tests.rs"]
mod tests;
