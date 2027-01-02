//! Core playback transitions: play, pause, resume, stop, seek, and read-here.

use super::state::Narration;
use super::transport::{
    Bug, Command, FocusPausedState, IdleState, LoadingState, LoadingWork, Message, MutantAnomaly,
    PausedOp, SeekPauseKind, SeekPausedState, Transition, TransitionPulses, Transport,
    UnderlyingPause, UserPauseOrigin, UserPausedState,
};
use super::types::{
    Anchor, Focus, FocusState, Load, LoadReason, PendingLoad, Rollover, Seek, Session, SleepState,
    Switch, VoiceSwitchState,
};

impl Narration {
    pub(super) fn start_seek(&mut self, request: u64, target: Anchor) -> Vec<Command> {
        // A seek owns the destination and retires any in-flight load/switch.
        self.voice_switch = VoiceSwitchState::None;
        self.mutant = MutantAnomaly::None;
        let seek = Seek { request, target };
        let previous = std::mem::take(&mut self.transport);
        let (mut session, paused_seek, underlying) = match previous {
            Transport::Idle(_) => unreachable!("user_seek rejects when idle"),
            Transport::Playing(session) => (session, false, UnderlyingPause::None),
            Transport::Loading(LoadingState { session, .. }) => {
                (session, false, UnderlyingPause::None)
            }
            Transport::UserPaused(UserPausedState {
                session, origin, ..
            }) => (session, true, UnderlyingPause::User(origin)),
            Transport::FocusPaused(FocusPausedState {
                session, origin, ..
            }) => (session, true, UnderlyingPause::Focus(origin)),
            Transport::SeekPaused(SeekPausedState {
                session,
                underlying,
                ..
            }) => (session, true, underlying),
        };
        session.rollover = None;
        let count = session.chapter_count;
        let duration_ms = session.current_duration();
        self.transport = if paused_seek {
            Transport::SeekPaused(SeekPausedState {
                session,
                kind: SeekPauseKind::PausedSeek {
                    seek,
                    resume_on_complete: false,
                },
                underlying,
            })
        } else {
            Transport::Loading(LoadingState {
                session,
                work: LoadingWork::Seek(seek),
            })
        };
        vec![Command::Seek {
            request,
            target,
            count,
            duration_ms,
        }]
    }

    pub(super) fn start_switch(&mut self, voice: String, speed: u32, target: Anchor) -> Vec<Command> {
        if matches!(self.mutant, MutantAnomaly::SwitchClearedSeekDuringSeek) {
            self.mutant = MutantAnomaly::None;
        }
        self.voice_switch = VoiceSwitchState::Preparing(Switch {
            voice: voice.clone(),
            speed,
            target,
        });
        vec![Command::PrepareSwitch {
            voice,
            speed,
            target,
            count: self.chapter_count(),
            duration_ms: self.current_duration(),
        }]
    }

    /// Settles an active session with no in-flight seek/load into `Playing`,
    /// `Loading`, or a paused state based on `underlying` and `focus_state`.
    pub(super) fn settle_session(&self, session: Session, underlying: UnderlyingPause) -> Transport {
        match underlying {
            UnderlyingPause::User(origin) => Transport::UserPaused(UserPausedState {
                session,
                origin,
                op: PausedOp::None,
            }),
            UnderlyingPause::Focus(origin) => Transport::FocusPaused(FocusPausedState {
                session,
                origin,
                op: PausedOp::None,
            }),
            UnderlyingPause::None => {
                if self.focus_state == FocusState::Held {
                    if session.chapter.is_some() || self.confirmed.is_some() {
                        Transport::Playing(session)
                    } else {
                        Transport::Loading(LoadingState {
                            session,
                            work: LoadingWork::AwaitingChapter,
                        })
                    }
                } else {
                    Transport::SeekPaused(SeekPausedState {
                        session,
                        kind: SeekPauseKind::Interrupted,
                        underlying: UnderlyingPause::None,
                    })
                }
            }
        }
    }

    /// Applies one message.
    pub fn update(&mut self, message: &Message) -> Transition {
        self.pulses = TransitionPulses::default();
        match message {
            Message::Play {
                request,
                target,
                count,
                duration_ms,
            } => self.play(*request, *target, *count, *duration_ms),
            Message::Pause => self.pause(),
            Message::Resume => self.resume(),
            Message::Stop => self.stop(),
            Message::Seek { request, target } => self.user_seek(*request, *target),
            Message::RetrySeek => self.retry_seek(),
            Message::ReadHere => self.read_here_message(),
            Message::SwitchVoice { voice, speed } => self.switch_voice(voice.clone(), *speed),
            Message::SetSpeed { voice, speed } => self.set_speed(voice, *speed),
            Message::Sleep { timer } => self.set_sleep(*timer),
            Message::MediaPlayPause => self.media_play_pause(),
            Message::SkipChapter { forward } => self.skip_chapter(*forward),
            Message::Fact(fact) => self.apply_fact(fact),
            Message::Player(fact) => self.player_fact(fact),
        }
    }


    pub(super) fn play(&mut self, request: u64, target: Anchor, count: usize, duration_ms: u64) -> Transition {
        self.focus_state.clear_resume_on_gain();
        self.mutant = MutantAnomaly::None;
        let had_pending_load = self.pending_load().is_some();
        let previous = std::mem::take(&mut self.transport);
        let mut session = match previous {
            Transport::Idle(IdleState::Stopped { .. }) => Session::default(),
            Transport::Idle(IdleState::ReadHere {
                chapter,
                chapter_count,
                continuation_spine,
                timeline,
            }) => Session {
                chapter,
                chapter_count,
                continuation_spine,
                timeline,
                rollover: None,
                sleep: SleepState::Off,
            },
            Transport::Loading(s) => s.session,
            Transport::Playing(s) => s,
            Transport::UserPaused(s) => s.session,
            Transport::FocusPaused(s) => s.session,
            Transport::SeekPaused(s) => s.session,
        };
        if let Some(chapter) = session.chapter
            && chapter.spine == target.spine
            && !had_pending_load
        {
            self.confirmed = Some(target);
            self.visible = Some(target);
            self.confirmed_request = request;
            self.transport = self.settle_session(session, UnderlyingPause::None);
            return Transition::accepted(Vec::new());
        }
        let count = if count == 0 {
            session.chapter_count
        } else {
            count
        };
        self.request_serial = self.request_serial.saturating_add(1);
        if let Some(chapter) = session.chapter
            && chapter.spine != target.spine
        {
            session.rollover = Some(Rollover {
                from: chapter.spine,
                to: target.spine,
            });
        }
        session.chapter = None;
        session.continuation_spine = Some(target.spine);
        session.chapter_count = count.max(session.chapter_count);
        let pending = PendingLoad {
            load: Load {
                request,
                target,
                count,
                duration_ms,
            },
            reason: LoadReason::Play,
        };
        self.transport = Transport::Loading(LoadingState {
            session,
            work: LoadingWork::Load(pending),
        });
        Transition::accepted(vec![Command::Load {
            request,
            target,
            count,
            duration_ms,
        }])
    }

    pub(super) fn pause(&mut self) -> Transition {
        self.focus_state.clear_resume_on_gain();
        if matches!(
            self.mutant,
            MutantAnomaly::FocusResumedUserPause | MutantAnomaly::MediaPauseDuringLoadingUnpaused
        ) {
            self.mutant = MutantAnomaly::None;
        }
        let previous = std::mem::take(&mut self.transport);
        self.transport = match previous {
            Transport::Idle(IdleState::Stopped { .. }) => {
                Transport::Idle(IdleState::Stopped { user_paused: true })
            }
            Transport::Idle(read_here @ IdleState::ReadHere { .. }) => Transport::Idle(read_here),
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
            Transport::FocusPaused(FocusPausedState { session, op, .. }) => {
                Transport::UserPaused(UserPausedState {
                    session,
                    origin: UserPauseOrigin::Explicit,
                    op,
                })
            }
            Transport::UserPaused(mut state) => {
                state.origin = UserPauseOrigin::Explicit;
                Transport::UserPaused(state)
            }
            Transport::SeekPaused(SeekPausedState { session, kind, .. }) => match kind {
                SeekPauseKind::PausedSeek { seek, .. } => Transport::SeekPaused(SeekPausedState {
                    session,
                    kind: SeekPauseKind::PausedSeek {
                        seek,
                        resume_on_complete: false,
                    },
                    underlying: UnderlyingPause::User(UserPauseOrigin::Explicit),
                }),
                SeekPauseKind::AwaitingActiveSeekResume { seek } => {
                    Transport::UserPaused(UserPausedState {
                        session,
                        origin: UserPauseOrigin::Explicit,
                        op: PausedOp::Seek(seek),
                    })
                }
                SeekPauseKind::FailedSeek(failed) => Transport::SeekPaused(SeekPausedState {
                    session,
                    kind: SeekPauseKind::FailedSeek(failed),
                    underlying: UnderlyingPause::User(UserPauseOrigin::Explicit),
                }),
                SeekPauseKind::Interrupted => Transport::UserPaused(UserPausedState {
                    session,
                    origin: UserPauseOrigin::Explicit,
                    op: PausedOp::None,
                }),
            },
        };
        if self.focus() == Focus::Lost {
            Transition::accepted(vec![Command::AbandonFocus])
        } else {
            Transition::accepted(Vec::new())
        }
    }

    pub(super) fn resume(&mut self) -> Transition {
        self.focus_state.clear_resume_on_gain();
        if matches!(
            self.mutant,
            MutantAnomaly::FocusResumedUserPause | MutantAnomaly::MediaPauseDuringLoadingUnpaused
        ) {
            self.mutant = MutantAnomaly::None;
        }
        let previous = std::mem::take(&mut self.transport);
        self.transport = match previous {
            Transport::Idle(IdleState::Stopped { .. }) => {
                Transport::Idle(IdleState::Stopped { user_paused: false })
            }
            Transport::Idle(read_here @ IdleState::ReadHere { .. }) => Transport::Idle(read_here),
            Transport::Playing(session) => Transport::Playing(session),
            Transport::Loading(LoadingState {
                session,
                work: LoadingWork::Seek(seek),
            }) => Transport::SeekPaused(SeekPausedState {
                session,
                kind: SeekPauseKind::AwaitingActiveSeekResume { seek },
                underlying: UnderlyingPause::None,
            }),
            Transport::Loading(state) => Transport::Loading(state),
            Transport::UserPaused(UserPausedState { session, op, .. })
            | Transport::FocusPaused(FocusPausedState { session, op, .. }) => match op {
                PausedOp::Seek(seek) => Transport::SeekPaused(SeekPausedState {
                    session,
                    kind: SeekPauseKind::AwaitingActiveSeekResume { seek },
                    underlying: UnderlyingPause::None,
                }),
                PausedOp::Load(load) => Transport::Loading(LoadingState {
                    session,
                    work: LoadingWork::Load(load),
                }),
                PausedOp::None => self.resume_session(session),
            },
            Transport::SeekPaused(SeekPausedState { session, kind, .. }) => match kind {
                SeekPauseKind::PausedSeek { seek, .. } => Transport::SeekPaused(SeekPausedState {
                    session,
                    kind: SeekPauseKind::PausedSeek {
                        seek,
                        resume_on_complete: true,
                    },
                    underlying: UnderlyingPause::None,
                }),
                SeekPauseKind::AwaitingActiveSeekResume { seek } => {
                    Transport::SeekPaused(SeekPausedState {
                        session,
                        kind: SeekPauseKind::AwaitingActiveSeekResume { seek },
                        underlying: UnderlyingPause::None,
                    })
                }
                SeekPauseKind::FailedSeek(_) | SeekPauseKind::Interrupted => {
                    self.resume_session(session)
                }
            },
        };
        Transition::accepted(Vec::new())
    }

    pub(super) fn resume_session(&self, session: Session) -> Transport {
        if session.chapter.is_some() || self.confirmed.is_some() {
            Transport::Playing(session)
        } else {
            Transport::Loading(LoadingState {
                session,
                work: LoadingWork::AwaitingChapter,
            })
        }
    }

    pub(super) fn stop(&mut self) -> Transition {
        self.focus_state.clear_resume_on_gain();
        self.voice_switch = VoiceSwitchState::None;
        self.mutant = MutantAnomaly::None;
        self.transport = Transport::Idle(IdleState::Stopped { user_paused: false });
        Transition::accepted(Vec::new())
    }

    fn user_seek(&mut self, request: u64, target: Anchor) -> Transition {
        if !self.is_active() {
            return Transition::rejected();
        }
        if self.pending_seek() == Some(Seek { request, target })
            || (self.pending_seek().is_none()
                && self.confirmed == Some(target)
                && self.failed_seek().is_none())
        {
            return Transition::rejected();
        }
        Transition::accepted(self.start_seek(request, target))
    }

    fn retry_seek(&mut self) -> Transition {
        let Transport::SeekPaused(SeekPausedState {
            kind: SeekPauseKind::FailedSeek(failed),
            ..
        }) = &self.transport
        else {
            return Transition::rejected();
        };
        let failed = *failed;
        let Transport::SeekPaused(SeekPausedState {
            session,
            underlying,
            ..
        }) = std::mem::take(&mut self.transport)
        else {
            unreachable!();
        };
        let count = session.chapter_count;
        let duration_ms = session.current_duration();
        self.transport = Transport::SeekPaused(SeekPausedState {
            session,
            kind: SeekPauseKind::PausedSeek {
                seek: Seek {
                    request: failed.token,
                    target: failed.target,
                },
                resume_on_complete: false,
            },
            underlying,
        });
        Transition::accepted(vec![Command::RetrySeek {
            token: failed.token,
            target: failed.target,
            count,
            duration_ms,
        }])
    }

    fn read_here_message(&mut self) -> Transition {
        self.focus_state.clear_resume_on_gain();
        let leaked_seek = self.pending_seek();
        let leaked_failed = self.failed_seek();
        let previous = std::mem::take(&mut self.transport);
        let (chapter, chapter_count, continuation_spine, timeline) = match previous {
            Transport::Idle(IdleState::Stopped { .. }) => (None, 0, None, None),
            Transport::Idle(IdleState::ReadHere {
                chapter,
                chapter_count,
                continuation_spine,
                timeline,
            }) => (chapter, chapter_count, continuation_spine, timeline),
            Transport::Loading(LoadingState { session, .. })
            | Transport::Playing(session)
            | Transport::UserPaused(UserPausedState { session, .. })
            | Transport::FocusPaused(FocusPausedState { session, .. })
            | Transport::SeekPaused(SeekPausedState { session, .. }) => (
                session.chapter,
                session.chapter_count,
                session.continuation_spine,
                session.timeline,
            ),
        };
        self.transport = Transport::Idle(IdleState::ReadHere {
            chapter,
            chapter_count,
            continuation_spine,
            timeline,
        });
        if !self.bugged(Bug::ReadHereKeepsPendingSeek) {
            self.voice_switch = VoiceSwitchState::None;
            self.mutant = MutantAnomaly::None;
        } else {
            // The historical service stopped the player but never retired the
            // unconfirmed load, so a late reply could still move the cursor.
            if let VoiceSwitchState::Deferred { switch, .. } = &self.voice_switch {
                self.voice_switch = VoiceSwitchState::Preparing(switch.clone());
            }
            self.mutant = MutantAnomaly::ReadHereLeakedSeek {
                pending_seek: leaked_seek,
                failed_seek: leaked_failed,
            };
        }
        Transition::accepted(Vec::new())
    }

}
