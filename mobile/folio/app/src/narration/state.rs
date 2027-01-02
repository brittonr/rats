//! Narration state struct, constructors, and read-only accessors.

use super::transport::{
    Bug, FocusPauseOrigin, FocusPausedState, IdleState, LoadingState, LoadingWork, MutantAnomaly,
    PausedOp, SeekPauseKind, SeekPausedState, TransitionPulses, Transport, UnderlyingPause,
    UserPauseOrigin, UserPausedState,
};
use super::types::{
    Anchor, Chapter, FailedSeek, Focus, FocusState, PendingLoad, Phase, Rollover, Seek,
    Session, SleepTimer, Switch, Timeline, VoiceSwitchState,
};

/// Complete narration state backed by explicit lifecycle ADTs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Narration {
    /// Mutually exclusive transport lifecycle state.
    pub transport: Transport,
    /// Audio focus ownership and auto-resume eligibility.
    pub focus_state: FocusState,
    /// Voice-switch deferral or in-flight preparation state.
    pub voice_switch: VoiceSwitchState,
    /// Last confirmed audible position.
    pub confirmed: Option<Anchor>,
    /// Cursor the reader may display.
    pub visible: Option<Anchor>,
    /// Request identity that produced the visible cursor.
    pub confirmed_request: u64,
    /// Serial for timeline tokens.
    pub timeline_serial: u64,
    /// Serial for load/seek identities.
    pub request_serial: u64,
    /// Current player voice.
    pub voice: String,
    /// Current speed in hundredths.
    pub speed: u32,
    /// Whether the application is in the background.
    pub backgrounded: bool,
    /// One-transition pulses cleared on every `update`/`apply_fact`.
    pub pulses: TransitionPulses,
    /// Injected historical bug, or `None` for the fixed model.
    pub bug: Option<Bug>,
    pub(super) mutant: MutantAnomaly,
}

impl Default for Narration {
    fn default() -> Self {
        Self {
            transport: Transport::default(),
            focus_state: FocusState::default(),
            voice_switch: VoiceSwitchState::default(),
            confirmed: None,
            visible: None,
            confirmed_request: 0,
            timeline_serial: 0,
            request_serial: 0,
            voice: "lantern".to_string(),
            speed: 100,
            backgrounded: false,
            pulses: TransitionPulses::default(),
            bug: None,
            mutant: MutantAnomaly::None,
        }
    }
}

impl Narration {
    /// Creates the fixed model.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a model mutant that reintroduces one historical bug.
    #[must_use]
    pub fn mutant(bug: Bug) -> Self {
        Self {
            bug: Some(bug),
            ..Self::default()
        }
    }

    pub(super) fn bugged(&self, bug: Bug) -> bool {
        self.bug == Some(bug)
    }

    /// Published transport phase derived directly from [`Transport`].
    #[must_use]
    pub fn phase(&self) -> Phase {
        if matches!(self.mutant, MutantAnomaly::FocusResumedUserPause) {
            return if self.pending_load().is_some() {
                Phase::Loading
            } else {
                Phase::Playing
            };
        }
        match &self.transport {
            Transport::Idle(IdleState::Stopped { .. }) => Phase::Stopped,
            Transport::Idle(IdleState::ReadHere { chapter, .. }) => {
                if chapter.is_some() || self.confirmed.is_some() {
                    Phase::Paused
                } else {
                    Phase::Stopped
                }
            }
            Transport::Loading(_) => Phase::Loading,
            Transport::Playing(_) => Phase::Playing,
            Transport::UserPaused(_) | Transport::FocusPaused(_) => Phase::Paused,
            Transport::SeekPaused(state) => {
                if matches!(state.kind, SeekPauseKind::PausedSeek { .. })
                    && self.bugged(Bug::PausedSeekPublishesLoading)
                {
                    Phase::Loading
                } else {
                    Phase::Paused
                }
            }
        }
    }

    /// Whether a playback session is active.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        !matches!(self.transport, Transport::Idle(_))
    }

    /// Whether a user (or route/sleep) pause is in effect.
    #[must_use]
    pub const fn is_user_paused(&self) -> bool {
        match &self.transport {
            Transport::Idle(IdleState::Stopped { user_paused }) => *user_paused,
            Transport::Idle(IdleState::ReadHere { .. }) => true,
            Transport::UserPaused(_) => true,
            Transport::SeekPaused(state) => matches!(state.underlying, UnderlyingPause::User(_)),
            Transport::Loading(_) | Transport::Playing(_) | Transport::FocusPaused(_) => false,
        }
    }

    /// Coarse audio focus state.
    #[must_use]
    pub const fn focus(&self) -> Focus {
        self.focus_state.focus()
    }

    /// Whether the current pause came from audio focus loss while playing.
    #[must_use]
    pub const fn is_paused_by_focus(&self) -> bool {
        match &self.transport {
            Transport::FocusPaused(state) => {
                matches!(state.origin, FocusPauseOrigin::FromPlaying)
            }
            Transport::SeekPaused(state) => {
                matches!(
                    state.underlying,
                    UnderlyingPause::Focus(FocusPauseOrigin::FromPlaying)
                )
            }
            _ => false,
        }
    }

    /// Whether focus regain should automatically resume playback.
    #[must_use]
    pub const fn resume_after_focus(&self) -> bool {
        self.focus_state.resume_on_gain()
    }

    /// Whether a seek that began while paused has not settled yet.
    #[must_use]
    pub const fn is_paused_seek(&self) -> bool {
        matches!(
            self.transport,
            Transport::SeekPaused(SeekPausedState {
                kind: SeekPauseKind::PausedSeek { .. },
                ..
            })
        )
    }

    /// Whether a user Resume is waiting for the pending seek to settle.
    #[must_use]
    pub const fn resume_after_seek(&self) -> bool {
        matches!(
            self.transport,
            Transport::SeekPaused(SeekPausedState {
                kind: SeekPauseKind::PausedSeek {
                    resume_on_complete: true,
                    ..
                } | SeekPauseKind::AwaitingActiveSeekResume { .. },
                ..
            })
        )
    }

    /// Unconfirmed position request, if any.
    #[must_use]
    pub const fn pending_seek(&self) -> Option<Seek> {
        if let MutantAnomaly::ReadHereLeakedSeek { pending_seek, .. } = self.mutant {
            return pending_seek;
        }
        match &self.transport {
            Transport::Loading(LoadingState {
                work: LoadingWork::Seek(seek),
                ..
            })
            | Transport::UserPaused(UserPausedState {
                op: PausedOp::Seek(seek),
                ..
            })
            | Transport::FocusPaused(FocusPausedState {
                op: PausedOp::Seek(seek),
                ..
            })
            | Transport::SeekPaused(SeekPausedState {
                kind: SeekPauseKind::PausedSeek { seek, .. }
                    | SeekPauseKind::AwaitingActiveSeekResume { seek },
                ..
            }) => Some(*seek),
            _ => None,
        }
    }

    /// Failed seek awaiting an explicit retry, if any.
    #[must_use]
    pub const fn failed_seek(&self) -> Option<FailedSeek> {
        if let MutantAnomaly::ReadHereLeakedSeek { failed_seek, .. } = self.mutant {
            return failed_seek;
        }
        match &self.transport {
            Transport::SeekPaused(SeekPausedState {
                kind: SeekPauseKind::FailedSeek(failed),
                ..
            }) => Some(*failed),
            _ => None,
        }
    }

    /// Confirmed chapter metadata, if any.
    #[must_use]
    pub const fn chapter(&self) -> Option<Chapter> {
        match &self.transport {
            Transport::Idle(IdleState::Stopped { .. }) => None,
            Transport::Idle(IdleState::ReadHere { chapter, .. }) => *chapter,
            Transport::Loading(s) => s.session.chapter,
            Transport::Playing(s) => s.chapter,
            Transport::UserPaused(s) => s.session.chapter,
            Transport::FocusPaused(s) => s.session.chapter,
            Transport::SeekPaused(s) => s.session.chapter,
        }
    }

    /// Last retained chapter count.
    #[must_use]
    pub const fn chapter_count(&self) -> usize {
        match &self.transport {
            Transport::Idle(IdleState::Stopped { .. }) => 0,
            Transport::Idle(IdleState::ReadHere { chapter_count, .. }) => *chapter_count,
            Transport::Loading(s) => s.session.chapter_count,
            Transport::Playing(s) => s.chapter_count,
            Transport::UserPaused(s) => s.session.chapter_count,
            Transport::FocusPaused(s) => s.session.chapter_count,
            Transport::SeekPaused(s) => s.session.chapter_count,
        }
    }

    /// Spine of a continuation being prepared, if any.
    #[must_use]
    pub const fn continuation_spine(&self) -> Option<usize> {
        match &self.transport {
            Transport::Idle(IdleState::Stopped { .. }) => None,
            Transport::Idle(IdleState::ReadHere {
                continuation_spine, ..
            }) => *continuation_spine,
            Transport::Loading(s) => s.session.continuation_spine,
            Transport::Playing(s) => s.continuation_spine,
            Transport::UserPaused(s) => s.session.continuation_spine,
            Transport::FocusPaused(s) => s.session.continuation_spine,
            Transport::SeekPaused(s) => s.session.continuation_spine,
        }
    }

    /// Published seekable timeline, if any.
    #[must_use]
    pub const fn timeline(&self) -> Option<Timeline> {
        match &self.transport {
            Transport::Idle(IdleState::Stopped { .. }) => None,
            Transport::Idle(IdleState::ReadHere { timeline, .. }) => *timeline,
            Transport::Loading(s) => s.session.timeline,
            Transport::Playing(s) => s.timeline,
            Transport::UserPaused(s) => s.session.timeline,
            Transport::FocusPaused(s) => s.session.timeline,
            Transport::SeekPaused(s) => s.session.timeline,
        }
    }

    /// In-flight chapter load, if any.
    #[must_use]
    pub const fn pending_load(&self) -> Option<PendingLoad> {
        match &self.transport {
            Transport::Loading(LoadingState {
                work: LoadingWork::Load(load),
                ..
            })
            | Transport::UserPaused(UserPausedState {
                op: PausedOp::Load(load),
                ..
            })
            | Transport::FocusPaused(FocusPausedState {
                op: PausedOp::Load(load),
                ..
            }) => Some(*load),
            _ => None,
        }
    }

    /// Pending voice switch, if any.
    #[must_use]
    pub const fn pending_switch(&self) -> Option<&Switch> {
        self.voice_switch.switch()
    }

    /// Whether the pending voice switch is deferred.
    #[must_use]
    pub const fn is_switch_deferred(&self) -> bool {
        self.voice_switch.is_deferred()
    }

    /// Whether a voice switch was requested while a seek was in flight.
    #[must_use]
    pub const fn switch_requested_during_seek(&self) -> bool {
        matches!(self.mutant, MutantAnomaly::SwitchClearedSeekDuringSeek)
            || self.voice_switch.requested_during_seek()
    }

    /// Active chapter rollover, if any.
    #[must_use]
    pub const fn rollover(&self) -> Option<Rollover> {
        match self.session() {
            Some(session) => session.rollover,
            None => None,
        }
    }

    /// Armed sleep timer (always `Off` when idle).
    #[must_use]
    pub const fn sleep_timer(&self) -> SleepTimer {
        match self.session() {
            Some(session) => session.sleep.to_timer(),
            None => SleepTimer::Off,
        }
    }

    /// Whether `ReadHere` settled the narration session.
    #[must_use]
    pub const fn is_read_here(&self) -> bool {
        matches!(self.transport, Transport::Idle(IdleState::ReadHere { .. }))
    }

    /// Whether a pause arrived while the chapter was loading (always `false`
    /// in the fixed ADT; retained for deterministic-simulation observation parity).
    #[must_use]
    pub const fn paused_during_loading(&self) -> bool {
        false
    }

    /// Whether a media toggle paused narration while the chapter was loading.
    #[must_use]
    pub const fn media_pause_during_loading(&self) -> bool {
        matches!(self.mutant, MutantAnomaly::MediaPauseDuringLoadingUnpaused)
            || matches!(
                self.transport,
                Transport::UserPaused(UserPausedState {
                    origin: UserPauseOrigin::MediaDuringLoading,
                    ..
                }) | Transport::SeekPaused(SeekPausedState {
                    underlying: UnderlyingPause::User(UserPauseOrigin::MediaDuringLoading),
                    ..
                })
            )
    }

    pub(super) const fn session(&self) -> Option<&Session> {
        match &self.transport {
            Transport::Idle(_) => None,
            Transport::Loading(s) => Some(&s.session),
            Transport::Playing(s) => Some(s),
            Transport::UserPaused(s) => Some(&s.session),
            Transport::FocusPaused(s) => Some(&s.session),
            Transport::SeekPaused(s) => Some(&s.session),
        }
    }

    pub(super) fn session_mut(&mut self) -> Option<&mut Session> {
        match &mut self.transport {
            Transport::Idle(_) => None,
            Transport::Loading(s) => Some(&mut s.session),
            Transport::Playing(s) => Some(s),
            Transport::UserPaused(s) => Some(&mut s.session),
            Transport::FocusPaused(s) => Some(&mut s.session),
            Transport::SeekPaused(s) => Some(&mut s.session),
        }
    }

    /// Spine a skip is based on.
    #[must_use]
    pub fn navigation_base(&self) -> Option<usize> {
        if self.bugged(Bug::LoadingSkipsUnavailable) {
            let loaded = self.chapter()?;
            return Some(loaded.spine);
        }
        if let Some(chapter) = self.chapter() {
            Some(chapter.spine)
        } else if let Some(confirmed) = self.confirmed {
            Some(confirmed.spine)
        } else {
            self.continuation_spine()
        }
    }

    /// Whether a chapter skip in one direction is available.
    #[must_use]
    pub fn can_skip(&self, forward: bool) -> bool {
        let count = self.chapter_count();
        if !matches!(
            self.phase(),
            Phase::Loading | Phase::Playing | Phase::Paused
        ) || count == 0
        {
            return false;
        }
        let Some(base) = self.navigation_base() else {
            return false;
        };
        if forward {
            base + 1 < count
        } else {
            base > 0
        }
    }

    /// Independently recomputes whether a skip invariant expects availability.
    #[must_use]
    pub fn skip_expected(&self, forward: bool) -> bool {
        let count = self.chapter_count();
        if !self.is_active()
            || !matches!(
                self.phase(),
                Phase::Loading | Phase::Playing | Phase::Paused
            )
            || count == 0
        {
            return false;
        }
        let base = self
            .chapter()
            .map(|chapter| chapter.spine)
            .or_else(|| self.confirmed.map(|anchor| anchor.spine))
            .or_else(|| self.continuation_spine());
        let Some(base) = base else {
            return false;
        };
        if forward {
            base + 1 < count
        } else {
            base > 0
        }
    }

    pub(super) fn current_duration(&self) -> u64 {
        self.chapter()
            .map(|chapter| chapter.duration_ms)
            .or_else(|| self.timeline().map(|timeline| timeline.duration_ms))
            .unwrap_or(0)
    }

}
