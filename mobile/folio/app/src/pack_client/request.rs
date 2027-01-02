//! A playback request owns its HTTP agent until the worker returns. The
//! service can retire that request without touching warming or offline jobs.

use std::sync::{Condvar, Mutex};
use std::time::Duration;

use anyhow::{Result, ensure};
use ureq::Agent;

struct State {
    generation: u64,
    agent: Option<Agent>,
}

pub(crate) struct RequestLane {
    state: Mutex<State>,
    changed: Condvar,
}

impl RequestLane {
    pub(crate) const fn new() -> Self {
        Self {
            state: Mutex::new(State { generation: 0, agent: None }),
            changed: Condvar::new(),
        }
    }

    pub(crate) fn advance(&self, generation: u64) {
        let agent = {
            let mut state = self.state.lock().unwrap_or_else(|err| err.into_inner());
            if generation <= state.generation {
                return;
            }
            state.generation = generation;
            state.agent.take()
        };
        if let Some(agent) = agent {
            self.changed.notify_all();
            // Clones share the pool. Shut down only this request's sockets,
            // outside the state lock so the worker can finish dropping it.
            agent.shutdown();
        }
    }

    pub(crate) fn ticket(&self, generation: u64) -> Ticket<'_> {
        Ticket { lane: self, generation }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Ticket<'a> {
    lane: &'a RequestLane,
    generation: u64,
}

impl<'a> Ticket<'a> {
    pub(crate) fn current(self) -> bool {
        let state = self.lane.state.lock().unwrap_or_else(|err| err.into_inner());
        self.generation == state.generation
    }

    pub(super) fn bind(self, agent: &Agent) -> Result<Active<'a>> {
        let mut state = self.lane.state.lock().unwrap_or_else(|err| err.into_inner());
        ensure!(self.generation == state.generation, "Audio request was superseded");
        state.agent = Some(agent.clone());
        Ok(Active(self))
    }

    pub(super) fn wait(self, delay: Duration) -> Result<()> {
        let state = self.lane.state.lock().unwrap_or_else(|err| err.into_inner());
        let (state, _) = self.lane.changed
            .wait_timeout_while(state, delay, |state| self.generation == state.generation)
            .unwrap_or_else(|err| err.into_inner());
        ensure!(self.generation == state.generation, "Audio request was superseded");
        Ok(())
    }
}

pub(super) struct Active<'a>(Ticket<'a>);

impl Drop for Active<'_> {
    fn drop(&mut self) {
        let mut state = self.0.lane.state.lock().unwrap_or_else(|err| err.into_inner());
        if self.0.generation == state.generation {
            state.agent = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn retirement_refuses_stale_registration_and_wakes_generation_poll() {
        const LIMIT: Duration = Duration::from_secs(2);
        let lane = RequestLane::new();
        lane.advance(1);
        let old = lane.ticket(1);
        let agent = Agent::new_with_defaults();
        let active = old.bind(&agent).unwrap();
        std::thread::scope(|scope| {
            let (entered, waiting) = mpsc::sync_channel(0);
            let (done, finished) = mpsc::sync_channel(1);
            scope.spawn(move || {
                entered.send(()).unwrap();
                done.send(old.wait(Duration::from_secs(5))).unwrap();
            });
            waiting.recv_timeout(LIMIT).unwrap();
            lane.advance(2);
            assert!(finished.recv_timeout(LIMIT).unwrap().is_err());
        });

        let fresh = lane.ticket(2);
        let next = Agent::new_with_defaults();
        let _fresh = fresh.bind(&next).unwrap();
        drop(active);
        assert!(old.bind(&agent).is_err());
        assert!(fresh.current());
        // An old guard must not remove the successor's shutdown handle.
        lane.advance(3);
        assert!(matches!(next.get("http://127.0.0.1:1/").call(),
            Err(ureq::Error::Io(error)) if error.kind() == std::io::ErrorKind::NotConnected));
    }
}
