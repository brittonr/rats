//! Bounded event draining for the terminal shell.
//!
//! A burst of physical events is handled before one redraw, so N queued
//! events do not rebuild and diff N frames. The budget is caller-supplied
//! data; the production shell uses one frame interval.

use crossterm::event::Event;
use std::io;
use std::time::{Duration, Instant};

/// Maximum events handled by one batch.
pub(super) const MAX_BATCH_EVENTS: usize = 64;
/// Wall-clock budget for draining a batch.
pub(super) const BATCH_BUDGET: Duration = Duration::from_millis(16);

/// Physical event source, injectable for deterministic tests.
pub(super) trait EventSource {
    /// Waits up to `timeout` for one event.
    fn poll(&mut self, timeout: Duration) -> io::Result<bool>;
    /// Reads one pending event.
    fn read(&mut self) -> io::Result<Event>;
}

/// Crossterm-backed physical source.
pub(super) struct CrosstermSource;

impl EventSource for CrosstermSource {
    fn poll(&mut self, timeout: Duration) -> io::Result<bool> {
        crossterm::event::poll(timeout)
    }

    fn read(&mut self) -> io::Result<Event> {
        crossterm::event::read()
    }
}

/// Drains events that are already available, stopping at the event or
/// wall-clock budget. The first event of a batch is read by the caller.
pub(super) fn drain_pending<S, C>(
    source: &mut S,
    budget: Duration,
    max_events: usize,
    mut now: C,
) -> io::Result<Vec<Event>>
where
    S: EventSource,
    C: FnMut() -> Instant,
{
    debug_assert!(max_events > 0);
    let started = now();
    let mut events = Vec::new();
    while events.len() < max_events {
        if now().saturating_duration_since(started) >= budget {
            break;
        }
        if !source.poll(Duration::ZERO)? {
            break;
        }
        events.push(source.read()?);
    }
    Ok(events)
}
