//! Voice switching, sleep timers, media controls, audio focus, and rollover events.

use super::focus;
use super::state::Narration;
use super::transport::{
    Bug, Command, FocusPauseOrigin, FocusPausedState, LoadingState, LoadingWork, MutantAnomaly,
    PausedOp, SeekPauseKind, SeekPausedState, Transition, Transport, UnderlyingPause,
    UserPauseOrigin, UserPausedState,
};
use super::types::{
    Anchor, Focus, FocusState, Load, LoadReason, PendingLoad, Phase, Rollover,
    SleepState, SleepTimer, Switch, SwitchDeferral, VoiceSwitchState,
};

impl Narration {
    pub(super) fn switch_voice(&mut self, voice: String, speed: u32) -> Transition {
        if voice == self.voice {
            self.pulses.reselect_seen = true;
            self.speed = speed;
            if !self.bugged(Bug::ReselectKeepsPendingSwitch) {
                self.voice_switch = VoiceSwitchState::None;
                if matches!(self.mutant, MutantAnomaly::SwitchClearedSeekDuringSeek) {
                    self.mutant = MutantAnomaly::None;
                }
            }
            return Transition::accepted(Vec::new());
        }
        let Some(target) = self.confirmed.or_else(|| {
            self.chapter()
                .map(|chapter| Anchor::new(chapter.spine, 0, 0))
        }) else {
            self.voice_switch = VoiceSwitchState::Deferred {
                switch: Switch {
                    voice,
                    speed,
                    target: Anchor::new(0, 0, 0),
                },
                reason: SwitchDeferral::WaitingForChapter,
            };
            return Transition::accepted(Vec::new());
        };
        if self.pending_seek().is_some() {
            if self.bugged(Bug::SwitchClearsPendingSeek) {
                let previous = std::mem::take(&mut self.transport);
                self.transport = match previous {
                    Transport::Loading(LoadingState { session, .. }) => {
                        Transport::Loading(LoadingState {
                            session,
                            work: LoadingWork::AwaitingChapter,
                        })
                    }
                    Transport::UserPaused(UserPausedState {
                        session, origin, ..
                    }) => Transport::UserPaused(UserPausedState {
                        session,
                        origin,
                        op: PausedOp::None,
                    }),
                    Transport::FocusPaused(FocusPausedState {
                        session, origin, ..
                    }) => Transport::FocusPaused(FocusPausedState {
                        session,
                        origin,
                        op: PausedOp::None,
                    }),
                    Transport::SeekPaused(SeekPausedState {
                        session,
                        underlying,
                        ..
                    }) => match underlying {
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
                    },
                    other => other,
                };
                self.voice_switch = VoiceSwitchState::Preparing(Switch {
                    voice: voice.clone(),
                    speed,
                    target,
                });
                self.mutant = MutantAnomaly::SwitchClearedSeekDuringSeek;
                return Transition::accepted(vec![Command::PrepareSwitch {
                    voice,
                    speed,
                    target,
                    count: self.chapter_count(),
                    duration_ms: self.current_duration(),
                }]);
            }
            self.voice_switch = VoiceSwitchState::Deferred {
                switch: Switch {
                    voice,
                    speed,
                    target,
                },
                reason: SwitchDeferral::WaitingForSeek,
            };
            return Transition::accepted(Vec::new());
        }
        if self.pending_load().is_some() || self.chapter().is_none() {
            self.voice_switch = VoiceSwitchState::Deferred {
                switch: Switch {
                    voice,
                    speed,
                    target,
                },
                reason: SwitchDeferral::WaitingForChapter,
            };
            return Transition::accepted(Vec::new());
        }
        Transition::accepted(self.start_switch(voice, speed, target))
    }

    pub(super) fn set_speed(&mut self, voice: &str, speed: u32) -> Transition {
        if voice == self.voice {
            self.speed = speed;
        }
        if let Some(pending) = self.voice_switch.switch_mut()
            && pending.voice == voice
        {
            pending.speed = speed;
        }
        Transition::accepted(Vec::new())
    }

    pub(super) fn set_sleep(&mut self, timer: SleepTimer) -> Transition {
        let Some(session) = self.session_mut() else {
            return if timer == SleepTimer::Off {
                Transition::accepted(vec![Command::CancelSleep])
            } else {
                Transition::rejected()
            };
        };
        session.sleep = SleepState::from_timer(timer);
        if timer == SleepTimer::Off {
            Transition::accepted(vec![Command::CancelSleep])
        } else {
            Transition::accepted(vec![Command::Sleep(timer)])
        }
    }

    pub(super) fn media_play_pause(&mut self) -> Transition {
        match self.phase() {
            Phase::Loading => {
                self.focus_state.clear_resume_on_gain();
                if self.bugged(Bug::LoadingPlayStartsOnDelivery) {
                    self.mutant = MutantAnomaly::MediaPauseDuringLoadingUnpaused;
                } else {
                    let previous = std::mem::take(&mut self.transport);
                    self.transport = match previous {
                        Transport::Loading(LoadingState { session, work }) => {
                            Transport::UserPaused(UserPausedState {
                                session,
                                origin: UserPauseOrigin::MediaDuringLoading,
                                op: work.into_paused_op(),
                            })
                        }
                        other => other,
                    };
                }
                Transition::accepted(Vec::new())
            }
            Phase::Playing => self.pause(),
            Phase::Paused => self.resume(),
            Phase::Stopped => {
                if let Some(anchor) = self.confirmed {
                    self.play(
                        self.request_serial.saturating_add(1),
                        anchor,
                        self.chapter_count(),
                        self.current_duration(),
                    )
                } else {
                    Transition::rejected()
                }
            }
        }
    }

    pub(super) fn skip_chapter(&mut self, forward: bool) -> Transition {
        if !self.can_skip(forward) {
            return Transition::rejected();
        }
        let base = self.navigation_base().unwrap_or(0);
        let spine = if forward {
            base.saturating_add(1)
        } else {
            base.saturating_sub(1)
        };
        let target = Anchor::new(spine, 0, 0);
        self.request_serial = self.request_serial.saturating_add(1);
        let request = self.request_serial;
        let from = self
            .timeline()
            .map(|timeline| timeline.spine)
            .or_else(|| self.confirmed.map(|anchor| anchor.spine))
            .unwrap_or(spine);
        let previous = std::mem::take(&mut self.transport);
        let (mut session, keep_paused) = match previous {
            Transport::Idle(_) => return Transition::rejected(),
            Transport::Playing(session) => (session, None),
            Transport::Loading(LoadingState { session, .. }) => (session, None),
            Transport::UserPaused(UserPausedState {
                session, origin, ..
            }) => (session, Some(UnderlyingPause::User(origin))),
            Transport::FocusPaused(FocusPausedState {
                session, origin, ..
            }) => (session, Some(UnderlyingPause::Focus(origin))),
            Transport::SeekPaused(SeekPausedState {
                session,
                kind,
                underlying,
            }) => {
                let stay_paused = matches!(kind, SeekPauseKind::PausedSeek { .. })
                    || matches!(underlying, UnderlyingPause::User(_));
                (
                    session,
                    if stay_paused {
                        Some(match underlying {
                            UnderlyingPause::User(origin) => UnderlyingPause::User(origin),
                            UnderlyingPause::Focus(origin) => UnderlyingPause::Focus(origin),
                            UnderlyingPause::None => UnderlyingPause::User(UserPauseOrigin::Explicit),
                        })
                    } else {
                        None
                    },
                )
            }
        };
        let count = session.chapter_count;
        let duration_ms = session.current_duration();
        session.rollover = Some(Rollover { from, to: spine });
        session.chapter = None;
        session.continuation_spine = Some(spine);
        let pending = PendingLoad {
            load: Load {
                request,
                target,
                count,
                duration_ms,
            },
            reason: LoadReason::Skip,
        };
        self.transport = match keep_paused {
            Some(UnderlyingPause::User(origin)) => Transport::UserPaused(UserPausedState {
                session,
                origin,
                op: PausedOp::Load(pending),
            }),
            Some(UnderlyingPause::Focus(origin)) => Transport::FocusPaused(FocusPausedState {
                session,
                origin,
                op: PausedOp::Load(pending),
            }),
            _ => Transport::Loading(LoadingState {
                session,
                work: LoadingWork::Load(pending),
            }),
        };
        Transition::accepted(vec![Command::Load {
            request,
            target,
            count,
            duration_ms,
        }])
    }

    pub(super) fn noisy_route(&mut self) -> Transition {
        if self.is_active() && matches!(self.phase(), Phase::Playing | Phase::Loading) {
            self.focus_state.clear_resume_on_gain();
            let previous = std::mem::take(&mut self.transport);
            self.transport = match previous {
                Transport::Playing(session) => Transport::UserPaused(UserPausedState {
                    session,
                    origin: UserPauseOrigin::Explicit,
                    op: PausedOp::None,
                }),
                Transport::Loading(LoadingState { session, work }) => {
                    Transport::UserPaused(UserPausedState {
                        session,
                        origin: UserPauseOrigin::Explicit,
                        op: work.into_paused_op(),
                    })
                }
                other => other,
            };
        }
        Transition::accepted(Vec::new())
    }

    pub(super) fn background(&mut self) -> Transition {
        // Background playback continues under the platform's foreground
        // service; losing visibility is not a transport decision.
        self.backgrounded = true;
        Transition::accepted(Vec::new())
    }

    pub(super) fn foreground(&mut self) -> Transition {
        // Returning to the foreground never starts playback. Only an explicit
        // Resume or a focus regain that followed an automatic focus pause can.
        self.backgrounded = false;
        Transition::accepted(Vec::new())
    }

    fn focus_context(&self) -> focus::FocusContext {
        let pause = if self.is_user_paused() {
            focus::PauseReason::User
        } else if self.media_pause_during_loading() {
            focus::PauseReason::MediaDuringLoading
        } else if self.paused_during_loading() {
            focus::PauseReason::DuringLoading
        } else if self.is_paused_by_focus() {
            focus::PauseReason::Focus
        } else {
            focus::PauseReason::None
        };
        let focus = match self.focus_state {
            FocusState::Held => focus::FocusOwnership::Held,
            FocusState::Lost { resume_on_gain } => {
                focus::FocusOwnership::Lost { resume_on_gain }
            }
        };
        focus::FocusContext {
            phase: self.phase(),
            pause,
            focus,
        }
    }

    pub(super) fn focus_lost(&mut self) -> Transition {
        let decision = focus::decide(self.focus_context(), focus::FocusChange::TransientLoss);
        self.focus_state = if decision.focus_held {
            FocusState::Held
        } else {
            FocusState::Lost {
                resume_on_gain: decision.resume_after_focus,
            }
        };
        if decision.pause {
            let origin = if decision.paused_by_focus {
                FocusPauseOrigin::FromPlaying
            } else {
                FocusPauseOrigin::FromLoading
            };
            let previous = std::mem::take(&mut self.transport);
            self.transport = match previous {
                Transport::Playing(session) => Transport::FocusPaused(FocusPausedState {
                    session,
                    origin,
                    op: PausedOp::None,
                }),
                Transport::Loading(LoadingState { session, work }) => {
                    Transport::FocusPaused(FocusPausedState {
                        session,
                        origin,
                        op: work.into_paused_op(),
                    })
                }
                other => other,
            };
        }
        Transition::accepted(Vec::new())
    }

    pub(super) fn focus_gain(&mut self) -> Transition {
        let decision = focus::decide(self.focus_context(), focus::FocusChange::Gain);
        let was_lost = self.focus() == Focus::Lost;
        let resumed = if self.bugged(Bug::FocusResumesAfterUserPause) {
            was_lost && self.chapter().is_some()
        } else {
            decision.resume
        };
        self.focus_state = if decision.focus_held {
            FocusState::Held
        } else {
            FocusState::Lost {
                resume_on_gain: false,
            }
        };
        if resumed {
            self.pulses.focus_resume_seen = true;
            if self.is_user_paused() && self.bugged(Bug::FocusResumesAfterUserPause) {
                self.mutant = MutantAnomaly::FocusResumedUserPause;
            } else {
                let previous = std::mem::take(&mut self.transport);
                self.transport = match previous {
                    Transport::FocusPaused(FocusPausedState { session, op, .. }) => match op {
                        PausedOp::Load(load) => Transport::Loading(LoadingState {
                            session,
                            work: LoadingWork::Load(load),
                        }),
                        PausedOp::Seek(seek) => Transport::Loading(LoadingState {
                            session,
                            work: LoadingWork::Seek(seek),
                        }),
                        PausedOp::None => Transport::Playing(session),
                    },
                    Transport::SeekPaused(SeekPausedState {
                        session,
                        kind: SeekPauseKind::Interrupted,
                        ..
                    }) => Transport::Playing(session),
                    other => other,
                };
            }
        } else if matches!(self.transport, Transport::FocusPaused(_)) {
            let Transport::FocusPaused(FocusPausedState { session, op, .. }) =
                std::mem::take(&mut self.transport)
            else {
                unreachable!();
            };
            self.transport = match op {
                PausedOp::None => Transport::SeekPaused(SeekPausedState {
                    session,
                    kind: SeekPauseKind::Interrupted,
                    underlying: UnderlyingPause::None,
                }),
                PausedOp::Load(load) => Transport::FocusPaused(FocusPausedState {
                    session,
                    origin: FocusPauseOrigin::FromLoading,
                    op: PausedOp::Load(load),
                }),
                PausedOp::Seek(seek) => Transport::SeekPaused(SeekPausedState {
                    session,
                    kind: SeekPauseKind::AwaitingActiveSeekResume { seek },
                    underlying: UnderlyingPause::None,
                }),
            };
        }
        Transition::accepted(Vec::new())
    }

    pub(super) fn chapter_ended(&mut self, duration_ms: u64) -> Transition {
        let Some(chapter) = self.chapter() else {
            return Transition::rejected();
        };
        if !self.is_active() || chapter.spine + 1 >= chapter.count {
            return Transition::rejected();
        }
        let to = chapter.spine + 1;
        let drop_timeline = self.bugged(Bug::RolloverDropsTimeline);
        self.request_serial = self.request_serial.saturating_add(1);
        let request = self.request_serial;
        let target = Anchor::new(to, 0, 0);
        let pending = PendingLoad {
            load: Load {
                request,
                target,
                count: chapter.count,
                duration_ms,
            },
            reason: LoadReason::Rollover,
        };
        let previous = std::mem::take(&mut self.transport);
        let (mut session, keep_paused) = match previous {
            Transport::Idle(_) => unreachable!(),
            Transport::Playing(session) => (session, None),
            Transport::Loading(LoadingState { session, .. }) => (session, None),
            Transport::UserPaused(UserPausedState {
                session, origin, ..
            }) => (session, Some(UnderlyingPause::User(origin))),
            Transport::FocusPaused(FocusPausedState {
                session, origin, ..
            }) => (session, Some(UnderlyingPause::Focus(origin))),
            Transport::SeekPaused(SeekPausedState {
                session,
                kind,
                underlying,
            }) => {
                let stay = matches!(kind, SeekPauseKind::PausedSeek { .. })
                    || matches!(underlying, UnderlyingPause::User(_));
                (
                    session,
                    if stay {
                        Some(underlying)
                    } else {
                        None
                    },
                )
            }
        };
        session.rollover = Some(Rollover {
            from: chapter.spine,
            to,
        });
        if drop_timeline {
            session.timeline = None;
        }
        session.chapter = None;
        session.continuation_spine = Some(to);
        self.transport = match keep_paused {
            Some(UnderlyingPause::User(origin)) => Transport::UserPaused(UserPausedState {
                session,
                origin,
                op: PausedOp::Load(pending),
            }),
            Some(UnderlyingPause::Focus(origin)) => Transport::FocusPaused(FocusPausedState {
                session,
                origin,
                op: PausedOp::Load(pending),
            }),
            _ => Transport::Loading(LoadingState {
                session,
                work: LoadingWork::Load(pending),
            }),
        };
        Transition::accepted(vec![Command::Load {
            request,
            target,
            count: chapter.count,
            duration_ms,
        }])
    }

}
