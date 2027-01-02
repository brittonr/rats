//! Fact application and player command outcome handlers.

use super::state::Narration;
use super::transport::{
    Command, Fact, FocusPausedState, LoadingState, LoadingWork, MutantAnomaly, Outcome, PausedOp,
    PlayerFact, SeekPauseKind, SeekPausedState, Transition, TransitionPulses, Transport,
    UnderlyingPause, UserPauseOrigin, UserPausedState,
};
use super::types::{
    Anchor, Chapter, FailedSeek, FocusState, Session, SleepState, SleepTimer, VoiceSwitchState,
};

impl Narration {
    /// Applies one external lifecycle fact.
    pub fn apply_fact(&mut self, fact: &Fact) -> Transition {
        self.pulses = TransitionPulses::default();
        match fact {
            Fact::FocusLost => self.focus_lost(),
            Fact::FocusGain => self.focus_gain(),
            Fact::AudioBecomingNoisy => self.noisy_route(),
            Fact::Background => self.background(),
            Fact::Foreground => self.foreground(),
            Fact::ChapterEnded { duration_ms } => self.chapter_ended(*duration_ms),
        }
    }

    pub(super) fn player_fact(&mut self, fact: &PlayerFact) -> Transition {
        match &fact.command {
            Command::Load {
                request,
                target,
                count,
                duration_ms,
            } => self.load_result(*request, *target, *count, *duration_ms, &fact.outcome),
            Command::Seek {
                request, target, ..
            } => self.seek_result(*request, *target, &fact.outcome),
            Command::RetrySeek { token, target, .. } => {
                self.seek_result(*token, *target, &fact.outcome)
            }
            Command::PrepareSwitch {
                voice,
                speed,
                target,
                ..
            } => self.switch_result(voice, *speed, *target, &fact.outcome),
            Command::Sleep(timer) => self.sleep_result(*timer, &fact.outcome),
            Command::CancelSleep | Command::AbandonFocus => Transition::rejected(),
        }
    }

    fn load_result(
        &mut self,
        request: u64,
        target: Anchor,
        count: usize,
        duration_ms: u64,
        outcome: &Outcome,
    ) -> Transition {
        let Some(pending) = self.pending_load() else {
            return Transition::rejected();
        };
        if pending.load.request != request {
            return Transition::rejected();
        }
        let previous = std::mem::take(&mut self.transport);
        match outcome {
            Outcome::Completed => {
                let chapter = Chapter {
                    spine: target.spine,
                    count,
                    duration_ms,
                };
                self.confirmed = Some(target);
                self.visible = Some(target);
                self.confirmed_request = request;
                let mut prepare = |session: &mut Session| {
                    session.chapter = Some(chapter);
                    session.chapter_count = count;
                    session.continuation_spine = None;
                    session.rollover = None;
                    session.prepare_timeline(chapter, &mut self.timeline_serial);
                };
                self.transport = match previous {
                    Transport::Loading(LoadingState { mut session, .. }) => {
                        prepare(&mut session);
                        if self.focus_state == FocusState::Held {
                            Transport::Playing(session)
                        } else {
                            Transport::SeekPaused(SeekPausedState {
                                session,
                                kind: SeekPauseKind::Interrupted,
                                underlying: UnderlyingPause::None,
                            })
                        }
                    }
                    Transport::UserPaused(UserPausedState {
                        mut session,
                        origin,
                        ..
                    }) => {
                        prepare(&mut session);
                        Transport::UserPaused(UserPausedState {
                            session,
                            origin,
                            op: PausedOp::None,
                        })
                    }
                    Transport::FocusPaused(FocusPausedState {
                        mut session,
                        origin,
                        ..
                    }) => {
                        prepare(&mut session);
                        Transport::FocusPaused(FocusPausedState {
                            session,
                            origin,
                            op: PausedOp::None,
                        })
                    }
                    other => other,
                };
                if let Some(pending_switch) = self.voice_switch.switch().cloned()
                    && self.pending_seek().is_none()
                {
                    return Transition::accepted(self.start_switch(
                        pending_switch.voice,
                        pending_switch.speed,
                        target,
                    ));
                }
                Transition::accepted(Vec::new())
            }
            Outcome::Failed { .. } | Outcome::Cancelled | Outcome::Superseded => {
                self.transport = match previous {
                    Transport::Loading(LoadingState { mut session, .. }) => {
                        session.rollover = None;
                        Transport::SeekPaused(SeekPausedState {
                            session,
                            kind: SeekPauseKind::Interrupted,
                            underlying: UnderlyingPause::None,
                        })
                    }
                    Transport::UserPaused(UserPausedState {
                        mut session,
                        origin,
                        ..
                    }) => {
                        session.rollover = None;
                        Transport::UserPaused(UserPausedState {
                            session,
                            origin,
                            op: PausedOp::None,
                        })
                    }
                    Transport::FocusPaused(FocusPausedState {
                        mut session,
                        origin,
                        ..
                    }) => {
                        session.rollover = None;
                        Transport::FocusPaused(FocusPausedState {
                            session,
                            origin,
                            op: PausedOp::None,
                        })
                    }
                    other => other,
                };
                Transition::accepted(Vec::new())
            }
        }
    }

    fn seek_result(&mut self, request: u64, target: Anchor, outcome: &Outcome) -> Transition {
        let Some(pending) = self.pending_seek() else {
            return Transition::rejected();
        };
        if pending.request != request {
            return Transition::rejected();
        }
        // Historical bug 554cf20 can leak a seek into Idle(ReadHere).
        if matches!(self.mutant, MutantAnomaly::ReadHereLeakedSeek { .. }) {
            self.mutant = MutantAnomaly::None;
            if matches!(outcome, Outcome::Completed) {
                self.confirmed = Some(target);
                self.visible = Some(target);
                self.confirmed_request = request;
            }
            return Transition::accepted(Vec::new());
        }
        let previous = std::mem::take(&mut self.transport);
        let (mut session, was_paused_seek, resume_after_seek, underlying) = match previous {
            Transport::Loading(LoadingState {
                session,
                work: LoadingWork::Seek(_),
            }) => (session, false, false, UnderlyingPause::None),
            Transport::UserPaused(UserPausedState {
                session,
                origin,
                op: PausedOp::Seek(_),
            }) => (session, false, false, UnderlyingPause::User(origin)),
            Transport::FocusPaused(FocusPausedState {
                session,
                origin,
                op: PausedOp::Seek(_),
            }) => (session, false, false, UnderlyingPause::Focus(origin)),
            Transport::SeekPaused(SeekPausedState {
                session,
                kind:
                    SeekPauseKind::PausedSeek {
                        resume_on_complete, ..
                    },
                underlying,
            }) => (session, true, resume_on_complete, underlying),
            Transport::SeekPaused(SeekPausedState {
                session,
                kind: SeekPauseKind::AwaitingActiveSeekResume { .. },
                underlying,
            }) => (session, false, true, underlying),
            other => {
                self.transport = other;
                return Transition::rejected();
            }
        };
        match outcome {
            Outcome::Completed => {
                self.confirmed = Some(target);
                self.visible = Some(target);
                self.confirmed_request = request;
                if session.chapter.is_none() {
                    session.chapter = Some(Chapter {
                        spine: target.spine,
                        count: session.chapter_count,
                        duration_ms: session.current_duration(),
                    });
                }
                if let VoiceSwitchState::Deferred { switch, .. } = &self.voice_switch {
                    let switch = switch.clone();
                    self.transport = if was_paused_seek {
                        match underlying {
                            UnderlyingPause::User(origin) => {
                                Transport::UserPaused(UserPausedState {
                                    session,
                                    origin,
                                    op: PausedOp::None,
                                })
                            }
                            UnderlyingPause::Focus(origin) => {
                                Transport::FocusPaused(FocusPausedState {
                                    session,
                                    origin,
                                    op: PausedOp::None,
                                })
                            }
                            UnderlyingPause::None => Transport::SeekPaused(SeekPausedState {
                                session,
                                kind: SeekPauseKind::Interrupted,
                                underlying: UnderlyingPause::None,
                            }),
                        }
                    } else if matches!(underlying, UnderlyingPause::None) && !resume_after_seek {
                        Transport::Loading(LoadingState {
                            session,
                            work: LoadingWork::AwaitingChapter,
                        })
                    } else {
                        self.settle_session(session, underlying)
                    };
                    return Transition::accepted(self.start_switch(
                        switch.voice,
                        switch.speed,
                        target,
                    ));
                }
                if was_paused_seek && !resume_after_seek {
                    self.transport = match underlying {
                        UnderlyingPause::User(origin) => Transport::UserPaused(UserPausedState {
                            session,
                            origin,
                            op: PausedOp::None,
                        }),
                        UnderlyingPause::Focus(origin) => {
                            Transport::FocusPaused(FocusPausedState {
                                session,
                                origin,
                                op: PausedOp::None,
                            })
                        }
                        UnderlyingPause::None => Transport::SeekPaused(SeekPausedState {
                            session,
                            kind: SeekPauseKind::Interrupted,
                            underlying: UnderlyingPause::None,
                        }),
                    };
                } else {
                    self.transport = self.settle_session(session, underlying);
                }
                Transition::accepted(Vec::new())
            }
            Outcome::Failed { .. } | Outcome::Cancelled | Outcome::Superseded => {
                if matches!(outcome, Outcome::Failed { .. }) {
                    self.transport = Transport::SeekPaused(SeekPausedState {
                        session,
                        kind: SeekPauseKind::FailedSeek(FailedSeek {
                            token: request,
                            target,
                        }),
                        underlying,
                    });
                } else {
                    self.transport = match underlying {
                        UnderlyingPause::User(origin) => Transport::UserPaused(UserPausedState {
                            session,
                            origin,
                            op: PausedOp::None,
                        }),
                        UnderlyingPause::Focus(origin) => {
                            Transport::FocusPaused(FocusPausedState {
                                session,
                                origin,
                                op: PausedOp::None,
                            })
                        }
                        UnderlyingPause::None => Transport::SeekPaused(SeekPausedState {
                            session,
                            kind: SeekPauseKind::Interrupted,
                            underlying: UnderlyingPause::None,
                        }),
                    };
                }
                if let Some(pending_switch) = self.voice_switch.switch().cloned() {
                    return Transition::accepted(self.start_switch(
                        pending_switch.voice,
                        pending_switch.speed,
                        self.confirmed.unwrap_or(target),
                    ));
                }
                Transition::accepted(Vec::new())
            }
        }
    }

    fn switch_result(
        &mut self,
        voice: &str,
        speed: u32,
        target: Anchor,
        outcome: &Outcome,
    ) -> Transition {
        let Some(pending) = self.voice_switch.switch().cloned() else {
            return Transition::rejected();
        };
        if pending.voice != voice {
            return Transition::rejected();
        }
        if matches!(self.mutant, MutantAnomaly::SwitchClearedSeekDuringSeek) {
            self.mutant = MutantAnomaly::None;
        }
        match outcome {
            Outcome::Completed => {
                self.voice = voice.to_string();
                self.speed = speed;
                self.voice_switch = VoiceSwitchState::None;
                // A voice switch preserves the confirmed position.
                if self.confirmed.is_none() {
                    self.confirmed = Some(target);
                    self.visible = Some(target);
                }
                Transition::accepted(Vec::new())
            }
            Outcome::Failed { .. } | Outcome::Cancelled | Outcome::Superseded => {
                self.voice_switch = VoiceSwitchState::None;
                Transition::accepted(Vec::new())
            }
        }
    }

    fn sleep_result(&mut self, timer: SleepTimer, outcome: &Outcome) -> Transition {
        if !self.is_active()
            || self.sleep_timer() != timer
            || timer == SleepTimer::Off
            || !matches!(outcome, Outcome::Completed)
        {
            return Transition::rejected();
        }
        self.pulses.sleep_expired_seen = true;
        self.focus_state.clear_resume_on_gain();
        let previous = std::mem::take(&mut self.transport);
        let (mut session, op) = match previous {
            Transport::Idle(_) => unreachable!(),
            Transport::Playing(session) => (session, PausedOp::None),
            Transport::Loading(LoadingState { session, work }) => (session, work.into_paused_op()),
            Transport::UserPaused(UserPausedState { session, op, .. })
            | Transport::FocusPaused(FocusPausedState { session, op, .. }) => (session, op),
            Transport::SeekPaused(SeekPausedState { session, kind, .. }) => match kind {
                SeekPauseKind::PausedSeek { seek, .. } => {
                    let mut session = session;
                    session.sleep = SleepState::Off;
                    self.transport = Transport::SeekPaused(SeekPausedState {
                        session,
                        kind: SeekPauseKind::PausedSeek {
                            seek,
                            resume_on_complete: false,
                        },
                        underlying: UnderlyingPause::User(UserPauseOrigin::Explicit),
                    });
                    return Transition::accepted(Vec::new());
                }
                SeekPauseKind::AwaitingActiveSeekResume { seek } => (session, PausedOp::Seek(seek)),
                SeekPauseKind::FailedSeek(failed) => {
                    let mut session = session;
                    session.sleep = SleepState::Off;
                    self.transport = Transport::SeekPaused(SeekPausedState {
                        session,
                        kind: SeekPauseKind::FailedSeek(failed),
                        underlying: UnderlyingPause::User(UserPauseOrigin::Explicit),
                    });
                    return Transition::accepted(Vec::new());
                }
                SeekPauseKind::Interrupted => (session, PausedOp::None),
            },
        };
        session.sleep = SleepState::Off;
        self.transport = Transport::UserPaused(UserPausedState {
            session,
            origin: UserPauseOrigin::Explicit,
            op,
        });
        Transition::accepted(Vec::new())
    }
}
