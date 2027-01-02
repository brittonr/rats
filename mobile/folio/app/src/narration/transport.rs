//! Transport lifecycle state machine types, commands, messages, and invariants.

use std::fmt;

use super::types::{
    Anchor, Chapter, FailedSeek, PendingLoad, Seek, Session, SleepTimer, Timeline,
};

/// Why the transport is inactive (`active == false`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdleState {
    /// Narration is fully stopped (initial state or after `Stop`).
    Stopped {
        /// A `Pause` arrived while already stopped; cleared by `Play`, `Resume`, or `Stop`.
        user_paused: bool,
    },
    /// `ReadHere` retired the active session while retaining display metadata.
    /// No load, seek, rollover, or sleep timer can exist in this state.
    ReadHere {
        /// Last confirmed chapter, if any.
        chapter: Option<Chapter>,
        /// Last retained chapter count.
        chapter_count: usize,
        /// Last continuation spine, if any.
        continuation_spine: Option<usize>,
        /// Last published timeline, if any.
        timeline: Option<Timeline>,
    },
}

impl Default for IdleState {
    fn default() -> Self {
        Self::Stopped { user_paused: false }
    }
}

/// Work currently in flight while the transport is in [`Transport::Loading`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadingWork {
    /// A chapter, skip, or rollover load is in flight.
    Load(PendingLoad),
    /// An unpaused seek is in flight.
    Seek(Seek),
    /// Resumed without a confirmed chapter yet.
    AwaitingChapter,
}

impl LoadingWork {
    pub(super) const fn into_paused_op(self) -> PausedOp {
        match self {
            Self::Load(load) => PausedOp::Load(load),
            Self::Seek(seek) => PausedOp::Seek(seek),
            Self::AwaitingChapter => PausedOp::None,
        }
    }
}

/// Active transport state while preparing a chapter or unpaused seek.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadingState {
    /// Active session metadata.
    pub session: Session,
    /// In-flight load or seek.
    pub work: LoadingWork,
}

/// At most one background operation still settling while paused.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PausedOp {
    /// Nothing in flight.
    #[default]
    None,
    /// A chapter/continuation/skip load is still finishing while paused.
    Load(PendingLoad),
    /// An unpaused seek was in flight when the pause arrived.
    Seek(Seek),
}

/// How an explicit user pause was entered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UserPauseOrigin {
    /// Explicit `Pause`, noisy output route, or sleep timer expiry.
    Explicit,
    /// A hardware/media play-pause toggle while a chapter was loading.
    MediaDuringLoading,
}

/// Active session paused explicitly by the user, route loss, or sleep expiry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserPausedState {
    /// Active session metadata.
    pub session: Session,
    /// Origin of this user pause.
    pub origin: UserPauseOrigin,
    /// Any background load or seek still finishing.
    pub op: PausedOp,
}

/// How audio focus loss paused the active session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusPauseOrigin {
    /// Focus was lost while actively producing audio (`paused_by_focus == true`).
    FromPlaying,
    /// Focus was lost while buffering before playback started (`paused_by_focus == false`).
    FromLoading,
}

/// Active session paused automatically due to audio focus loss.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusPausedState {
    /// Active session metadata.
    pub session: Session,
    /// Whether focus loss arrived during playing or loading.
    pub origin: FocusPauseOrigin,
    /// Any background load or seek still finishing.
    pub op: PausedOp,
}

/// Underlying pause attribution preserved across a seek or retry while paused.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UnderlyingPause {
    /// No user or focus pause owns the session beneath the seek.
    #[default]
    None,
    /// A user pause owns the session beneath the seek.
    User(UserPauseOrigin),
    /// An automatic focus pause owns the session beneath the seek.
    Focus(FocusPauseOrigin),
}

/// Why the active session is in [`Transport::SeekPaused`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeekPauseKind {
    /// A seek initiated while paused (or retried after failure) is in flight.
    PausedSeek {
        /// Pending seek request.
        seek: Seek,
        /// User tapped Resume while this paused seek is still settling.
        resume_on_complete: bool,
    },
    /// User tapped Resume while an unpaused seek was in flight.
    AwaitingActiveSeekResume {
        /// Pending seek request.
        seek: Seek,
    },
    /// The last seek failed and awaits an explicit `RetrySeek`.
    FailedSeek(FailedSeek),
    /// A load or seek was cancelled/failed leaving the session paused without
    /// user or focus attribution.
    Interrupted,
}

/// Active session paused on a paused/failed/interrupted seek or cancelled load.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeekPausedState {
    /// Active session metadata.
    pub session: Session,
    /// Seek or interruption sub-state.
    pub kind: SeekPauseKind,
    /// Underlying user/focus pause preserved while the seek settles.
    pub underlying: UnderlyingPause,
}

/// Mutually exclusive narration transport lifecycle.
///
/// Impossible combinations—such as `active == false` while `paused_by_focus`,
/// `loading` while `playing`, `seek_in_flight` without a session, or
/// `failed_seek` alongside a `pending_seek`—are unrepresentable at compile time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Transport {
    /// No active playback session.
    Idle(IdleState),
    /// Active session preparing a chapter or unpaused seek.
    Loading(LoadingState),
    /// Active session producing audio.
    Playing(Session),
    /// Active session paused by user action, noisy route, sleep timer, or media toggle.
    UserPaused(UserPausedState),
    /// Active session paused automatically by audio focus loss.
    FocusPaused(FocusPausedState),
    /// Active session paused for a paused/failed seek or interrupted load.
    SeekPaused(SeekPausedState),
}

impl Default for Transport {
    fn default() -> Self {
        Self::Idle(IdleState::default())
    }
}

/// One-transition pulses cleared at the start of every `update`/`apply_fact`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TransitionPulses {
    /// Pulse set on the transition that reselected the current voice.
    pub reselect_seen: bool,
    /// Pulse set when focus regain resumed playback.
    pub focus_resume_seen: bool,
    /// Pulse set when a sleep timer expired.
    pub sleep_expired_seen: bool,
}

/// Anomaly overlay populated exclusively when `Narration::bug` is `Some(...)`
/// to faithfully reproduce historical bugs whose states are unrepresentable in
/// the fixed [`Transport`] ADT. Always [`MutantAnomaly::None`] in the fixed model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum MutantAnomaly {
    #[default]
    None,
    /// Historical bug `af783d1`: focus gain published `Playing` despite `UserPaused`.
    FocusResumedUserPause,
    /// Historical bug `7e04371`: media pause during loading stayed unpaused and started on delivery.
    MediaPauseDuringLoadingUnpaused,
    /// Historical bug `f82f753`: voice switch cleared an in-flight seek while flagged as requested during seek.
    SwitchClearedSeekDuringSeek,
    /// Historical bug `554cf20`: Read here left an unconfirmed seek/switch alive after stopping the session.
    ReadHereLeakedSeek {
        pending_seek: Option<Seek>,
        failed_seek: Option<FailedSeek>,
    },
}

/// A command the platform must execute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// Load a chapter or requested part.
    Load {
        /// Request identity echoed by the result.
        request: u64,
        /// Destination.
        target: Anchor,
        /// Chapter count.
        count: usize,
        /// Expected duration.
        duration_ms: u64,
    },
    /// Seek inside the live chapter.
    Seek {
        /// Request identity echoed by the result.
        request: u64,
        /// Destination.
        target: Anchor,
        /// Chapter count.
        count: usize,
        /// Expected duration.
        duration_ms: u64,
    },
    /// Retry a failed seek.
    RetrySeek {
        /// Retry request identity.
        token: u64,
        /// Destination.
        target: Anchor,
        /// Chapter count.
        count: usize,
        /// Expected duration.
        duration_ms: u64,
    },
    /// Prepare a new voice at the confirmed position.
    PrepareSwitch {
        /// Target voice.
        voice: String,
        /// Playback speed in hundredths.
        speed: u32,
        /// Confirmed destination.
        target: Anchor,
        /// Chapter count.
        count: usize,
        /// Expected duration.
        duration_ms: u64,
    },
    /// Arm a sleep timer.
    Sleep(SleepTimer),
    /// Cancel the sleep timer.
    CancelSleep,
    /// Release audio focus after a user pause.
    AbandonFocus,
}

/// Typed result of one command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The command completed successfully.
    Completed,
    /// The command failed with a semantic code.
    Failed {
        /// Stable failure code.
        code: String,
    },
    /// The command was cancelled.
    Cancelled,
    /// A newer command superseded this one.
    Superseded,
}

/// One command result delivered back to the model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerFact {
    /// The command that produced the result.
    pub command: Command,
    /// Typed result.
    pub outcome: Outcome,
}

/// A user or platform message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    /// Start or restart narration at a destination.
    Play {
        /// Injected request identity.
        request: u64,
        /// Destination.
        target: Anchor,
        /// Chapter count.
        count: usize,
        /// Expected duration.
        duration_ms: u64,
    },
    /// A user Pause.
    Pause,
    /// A user Resume.
    Resume,
    /// Stop narration and retire the session.
    Stop,
    /// Seek to a new destination.
    Seek {
        /// Injected request identity.
        request: u64,
        /// Destination.
        target: Anchor,
    },
    /// Retry the last failed seek.
    RetrySeek,
    /// Return to the reading page.
    ReadHere,
    /// Select a voice, or reselect the current one.
    SwitchVoice {
        /// Target voice.
        voice: String,
        /// Playback speed in hundredths.
        speed: u32,
    },
    /// Change playback speed for a voice.
    SetSpeed {
        /// Voice whose speed changes.
        voice: String,
        /// New speed in hundredths.
        speed: u32,
    },
    /// Arm or cancel the sleep timer.
    Sleep {
        /// New timer.
        timer: SleepTimer,
    },
    /// A hardware or media-session play/pause toggle.
    MediaPlayPause,
    /// Skip one chapter.
    SkipChapter {
        /// True for the next chapter.
        forward: bool,
    },
    /// An external lifecycle fact delivered by the scheduler.
    Fact(Fact),
    /// A result from a previously issued command.
    Player(PlayerFact),
}

/// An external lifecycle fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fact {
    /// Audio focus was lost transiently.
    FocusLost,
    /// Audio focus was regained.
    FocusGain,
    /// The route became noisy, for example when headphones unplugged.
    AudioBecomingNoisy,
    /// The application moved to the background.
    Background,
    /// The application returned to the foreground.
    Foreground,
    /// The player reached the end of the confirmed chapter.
    ChapterEnded {
        /// Duration of the chapter being prepared.
        duration_ms: u64,
    },
}

/// A historical bug that a model mutant reintroduces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bug {
    /// Resume on focus gain even after the user paused (`af783d1`).
    FocusResumesAfterUserPause,
    /// Treat a media toggle during buffering as Play (`7e04371`).
    LoadingPlayStartsOnDelivery,
    /// Publish Loading for a seek that started while paused (`63607e1`).
    PausedSeekPublishesLoading,
    /// Let a voice switch clear an unfinished seek (`f82f753`).
    SwitchClearsPendingSeek,
    /// Keep a pending switch when the current voice is reselected (`a1c295a`).
    ReselectKeepsPendingSwitch,
    /// Let Read here leave a pending seek (`554cf20`).
    ReadHereKeepsPendingSeek,
    /// Clear the seekable timeline during rollover (`fc4994d`).
    RolloverDropsTimeline,
    /// Withdraw chapter skips while no chapter is loaded (`3909763`).
    LoadingSkipsUnavailable,
}

impl Bug {
    /// Stable fixture name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::FocusResumesAfterUserPause => "af783d1",
            Self::LoadingPlayStartsOnDelivery => "7e04371",
            Self::PausedSeekPublishesLoading => "63607e1",
            Self::SwitchClearsPendingSeek => "f82f753",
            Self::ReselectKeepsPendingSwitch => "a1c295a",
            Self::ReadHereKeepsPendingSeek => "554cf20",
            Self::RolloverDropsTimeline => "fc4994d",
            Self::LoadingSkipsUnavailable => "3909763",
        }
    }
}

/// Stable invariant IDs.
pub mod invariant {
    /// A user Pause is never overridden.
    pub const NO_UNREQUESTED_RESUME: &str = "folio.narration.no-unrequested-resume";
    /// A paused seek stays published as paused and keeps Resume/retry.
    pub const PAUSED_SEEK_STAYS_PAUSED: &str = "folio.narration.paused-seek-stays-paused";
    /// Read here settles pending seeks and switches.
    pub const READ_HERE_SETTLES: &str = "folio.narration.read-here-settles";
    /// A switch requested during a seek waits for that seek.
    pub const SWITCH_DEFERS_TO_SEEK: &str = "folio.narration.switch-defers-to-seek";
    /// Reselecting the current voice cancels a pending switch.
    pub const RESELECT_CANCELS_SWITCH: &str = "folio.narration.reselect-cancels-switch";
    /// A pause during buffering holds through delivery.
    pub const LOADING_PAUSE_HOLDS: &str = "folio.narration.loading-pause-holds";
    /// A rollover keeps the confirmed chapter's timeline.
    pub const ROLLOVER_KEEPS_TIMELINE: &str = "folio.narration.rollover-keeps-timeline";
    /// Chapter skips remain available while a chapter is loading.
    pub const LOADING_KEEPS_SKIPS: &str = "folio.narration.loading-keeps-skips";
    /// The visible cursor only moves on accepted position requests.
    pub const VISIBLE_MATCHES_CONFIRMED: &str = "folio.narration.visible-matches-confirmed";
    /// Sleep expiry pauses narration.
    pub const SLEEP_EXPIRY_PAUSES: &str = "folio.narration.sleep-expiry-pauses";
    /// Backgrounding never resumes a user-paused session.
    pub const LIFECYCLE_KEEPS_USER_PAUSE: &str = "folio.narration.lifecycle-keeps-user-pause";
}

/// All stable invariant IDs in declaration order.
pub const INVARIANTS: [&str; 11] = [
    invariant::NO_UNREQUESTED_RESUME,
    invariant::PAUSED_SEEK_STAYS_PAUSED,
    invariant::READ_HERE_SETTLES,
    invariant::SWITCH_DEFERS_TO_SEEK,
    invariant::RESELECT_CANCELS_SWITCH,
    invariant::LOADING_PAUSE_HOLDS,
    invariant::ROLLOVER_KEEPS_TIMELINE,
    invariant::LOADING_KEEPS_SKIPS,
    invariant::VISIBLE_MATCHES_CONFIRMED,
    invariant::SLEEP_EXPIRY_PAUSES,
    invariant::LIFECYCLE_KEEPS_USER_PAUSE,
];


/// Pure transition result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transition {
    /// Whether the input was accepted.
    pub accepted: bool,
    /// Commands the platform must execute.
    pub commands: Vec<Command>,
}

impl Transition {
    /// Creates an accepted transition.
    #[must_use]
    pub const fn accepted(commands: Vec<Command>) -> Self {
        Self {
            accepted: true,
            commands,
        }
    }

    /// Creates a transition that rejected the input.
    #[must_use]
    pub const fn rejected() -> Self {
        Self {
            accepted: false,
            commands: Vec::new(),
        }
    }
}

impl fmt::Display for Bug {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}
