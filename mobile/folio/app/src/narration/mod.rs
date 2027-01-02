//! Folio's pure narration decision model.
//!
//! The model consumes user intents, platform facts, and typed player results.
//! It owns every narration decision: audio focus and route, seeks and retries,
//! voice switches, sleep timers, buffering and media buttons, and chapter
//! rollover. The Android service forwards facts and executes the returned
//! commands; it holds no duplicate decision branch.
//!
//! Nothing here reads a clock, thread, filesystem, process counter, or
//! `cfg!(target_os)`. Request identities and playback capability are inputs.
//!
//! Lifecycle state is encoded as mutually exclusive Rust ADTs ([`Transport`],
//! [`FocusState`], [`VoiceSwitchState`], [`SleepState`]) so invalid flag
//! combinations—such as an inactive session that is focus-paused, a playing
//! session with an in-flight load or seek, or a deferred voice switch with no
//! switch target—are unrepresentable at compile time.

use std::fmt;

pub mod focus;
pub mod media;
pub mod rollover;
pub mod route;
pub mod seek;
pub mod sleep;
pub mod voice;

/// Stable subject ID used by the deterministic simulation.
pub const SUBJECT_ID: &str = "folio.narration";
/// Stable subject version for the fixed model.
pub const SUBJECT_VERSION: &str = "v1";

/// Published transport phase.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// Narration is fully stopped.
    #[default]
    Stopped,
    /// A part, seek, or chapter is being prepared.
    Loading,
    /// The player is producing audio.
    Playing,
    /// The player is paused but its session is live.
    Paused,
}

impl Phase {
    /// Stable observation label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stopped => "stopped",
            Self::Loading => "loading",
            Self::Playing => "playing",
            Self::Paused => "paused",
        }
    }

    /// Parses a published phase; Android's error state publishes as stopped.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "stopped" => Some(Self::Stopped),
            "loading" => Some(Self::Loading),
            "playing" => Some(Self::Playing),
            "paused" => Some(Self::Paused),
            "error" => Some(Self::Stopped),
            _ => None,
        }
    }
}

/// Audio focus state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Focus {
    /// Focus is held.
    #[default]
    Held,
    /// A transient loss is in effect.
    Lost,
}

/// Audio focus ownership and auto-resume eligibility.
///
/// Encoding `resume_on_gain` inside [`FocusState::Lost`] makes it impossible
/// to represent a held focus that is simultaneously waiting to resume on gain.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FocusState {
    /// Audio focus is held.
    #[default]
    Held,
    /// Audio focus is lost; `resume_on_gain` tracks whether a subsequent gain
    /// may automatically resume playback.
    Lost {
        /// Whether focus regain should resume playback.
        resume_on_gain: bool,
    },
}

impl FocusState {
    /// Coarse focus view.
    #[must_use]
    pub const fn focus(self) -> Focus {
        match self {
            Self::Held => Focus::Held,
            Self::Lost { .. } => Focus::Lost,
        }
    }

    /// Whether regaining focus should automatically resume playback.
    #[must_use]
    pub const fn resume_on_gain(self) -> bool {
        matches!(self, Self::Lost { resume_on_gain: true })
    }

    /// Clears any pending auto-resume while preserving whether focus is lost.
    pub fn clear_resume_on_gain(&mut self) {
        if let Self::Lost { resume_on_gain } = self {
            *resume_on_gain = false;
        }
    }
}

/// Sleep timer selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SleepTimer {
    /// No timer.
    #[default]
    Off,
    /// Fifteen minutes.
    Min15,
    /// Thirty minutes.
    Min30,
    /// Pause at the current chapter's end.
    ChapterEnd,
}

impl SleepTimer {
    /// Stable observation label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Min15 => "15m",
            Self::Min30 => "30m",
            Self::ChapterEnd => "chapter",
        }
    }

    /// Parses the published timer selection.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "off" => Some(Self::Off),
            "15m" => Some(Self::Min15),
            "30m" => Some(Self::Min30),
            "chapter" => Some(Self::ChapterEnd),
            _ => None,
        }
    }

    /// Minutes the platform schedules before expiry; chapter-end waits instead.
    #[must_use]
    pub const fn minutes(self) -> u32 {
        match self {
            Self::Off | Self::ChapterEnd => 0,
            Self::Min15 => 15,
            Self::Min30 => 30,
        }
    }
}

/// Non-off sleep timer target; makes `Armed(Off)` unrepresentable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmedSleep {
    /// Fifteen minutes.
    Min15,
    /// Thirty minutes.
    Min30,
    /// Pause at the current chapter's end.
    ChapterEnd,
}

/// Sleep timer sub-state owned by an active narration session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SleepState {
    /// No sleep timer is armed.
    #[default]
    Off,
    /// A sleep timer is armed and awaiting expiry or cancellation.
    Armed(ArmedSleep),
}

impl SleepState {
    /// Converts a wire [`SleepTimer`] into a typed [`SleepState`].
    #[must_use]
    pub const fn from_timer(timer: SleepTimer) -> Self {
        match timer {
            SleepTimer::Off => Self::Off,
            SleepTimer::Min15 => Self::Armed(ArmedSleep::Min15),
            SleepTimer::Min30 => Self::Armed(ArmedSleep::Min30),
            SleepTimer::ChapterEnd => Self::Armed(ArmedSleep::ChapterEnd),
        }
    }

    /// Projects back to the published [`SleepTimer`].
    #[must_use]
    pub const fn to_timer(self) -> SleepTimer {
        match self {
            Self::Off => SleepTimer::Off,
            Self::Armed(ArmedSleep::Min15) => SleepTimer::Min15,
            Self::Armed(ArmedSleep::Min30) => SleepTimer::Min30,
            Self::Armed(ArmedSleep::ChapterEnd) => SleepTimer::ChapterEnd,
        }
    }
}

/// A byte position inside an EPUB spine item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Anchor {
    /// Spine item index.
    pub spine: usize,
    /// Block index within the chapter.
    pub block: usize,
    /// Byte offset within the block.
    pub offset: usize,
}

impl Anchor {
    /// Creates an anchor.
    #[must_use]
    pub const fn new(spine: usize, block: usize, offset: usize) -> Self {
        Self {
            spine,
            block,
            offset,
        }
    }
}

/// A confirmed or requested chapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chapter {
    /// Spine item index.
    pub spine: usize,
    /// Total spine items in the book.
    pub count: usize,
    /// Chapter duration in milliseconds.
    pub duration_ms: u64,
}

/// Published seekable timeline for one chapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timeline {
    /// Rotating token published to the media session.
    pub token: u64,
    /// Chapter spine the timeline addresses.
    pub spine: usize,
    /// Chapter duration in milliseconds.
    pub duration_ms: u64,
}

/// One pending position request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seek {
    /// Injected request identity.
    pub request: u64,
    /// Requested destination.
    pub target: Anchor,
}

/// A failed seek that offers an explicit retry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FailedSeek {
    /// Request identity reused by the retry.
    pub token: u64,
    /// Destination the retry will address.
    pub target: Anchor,
}

/// A voice switch that has not reached the player yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switch {
    /// Target voice.
    pub voice: String,
    /// Playback speed in hundredths.
    pub speed: u32,
    /// Confirmed position the new voice starts from.
    pub target: Anchor,
}

/// Why a pending voice switch has not been sent to the player yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchDeferral {
    /// Waiting for an active chapter load to settle.
    WaitingForChapter,
    /// Waiting for an in-flight seek to settle before switching voice.
    WaitingForSeek,
}

/// Voice-switch sub-state.
///
/// Replaces the `(pending_switch, switch_deferred, switch_requested_during_seek)`
/// triple so deferral flags cannot exist without a target [`Switch`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum VoiceSwitchState {
    /// No voice switch is pending.
    #[default]
    None,
    /// Switch is deferred until an in-flight seek or chapter load settles.
    Deferred {
        /// Target voice, speed, and anchor.
        switch: Switch,
        /// Why preparation has not started yet.
        reason: SwitchDeferral,
    },
    /// A `PrepareSwitch` command is in flight with the player.
    Preparing(Switch),
}

impl VoiceSwitchState {
    /// Pending switch target, if any.
    #[must_use]
    pub const fn switch(&self) -> Option<&Switch> {
        match self {
            Self::None => None,
            Self::Deferred { switch, .. } | Self::Preparing(switch) => Some(switch),
        }
    }

    /// Mutable access to the pending switch target, if any.
    pub fn switch_mut(&mut self) -> Option<&mut Switch> {
        match self {
            Self::None => None,
            Self::Deferred { switch, .. } | Self::Preparing(switch) => Some(switch),
        }
    }

    /// Whether the switch is currently deferred.
    #[must_use]
    pub const fn is_deferred(&self) -> bool {
        matches!(self, Self::Deferred { .. })
    }

    /// Whether the switch was requested while a seek was in flight.
    #[must_use]
    pub const fn requested_during_seek(&self) -> bool {
        matches!(
            self,
            Self::Deferred {
                reason: SwitchDeferral::WaitingForSeek,
                ..
            }
        )
    }
}

/// One pending or completed chapter rollover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rollover {
    /// Chapter whose timeline stays published.
    pub from: usize,
    /// Chapter being prepared.
    pub to: usize,
}

/// A player load that has not completed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Load {
    /// Injected request identity.
    pub request: u64,
    /// Destination.
    pub target: Anchor,
    /// Chapter count known when the load began.
    pub count: usize,
    /// Expected duration; `0` when unknown until ready.
    pub duration_ms: u64,
}

/// Why a load is in flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadReason {
    /// A user Play started the load.
    Play,
    /// A seek superseded a load.
    Seek,
    /// A chapter skip started the load.
    Skip,
    /// Automatic continuation at a chapter end.
    Rollover,
    /// A retry of an interrupted passage seek.
    Retry,
}

/// A load in flight together with its reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingLoad {
    /// Load request.
    pub load: Load,
    /// Why the load exists.
    pub reason: LoadReason,
}

/// Session-scoped narration metadata that exists only while a session is active.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Session {
    /// Confirmed chapter metadata.
    pub chapter: Option<Chapter>,
    /// Last retained chapter count.
    pub chapter_count: usize,
    /// Spine of a continuation being prepared.
    pub continuation_spine: Option<usize>,
    /// Published seekable timeline.
    pub timeline: Option<Timeline>,
    /// Rollover keeping the previous timeline published.
    pub rollover: Option<Rollover>,
    /// Armed sleep timer for this active session.
    pub sleep: SleepState,
}

impl Session {
    fn current_duration(&self) -> u64 {
        self.chapter
            .map(|chapter| chapter.duration_ms)
            .or_else(|| self.timeline.map(|timeline| timeline.duration_ms))
            .unwrap_or(0)
    }

    fn prepare_timeline(&mut self, chapter: Chapter, timeline_serial: &mut u64) {
        if chapter.duration_ms == 0 {
            self.timeline = None;
            return;
        }
        let rotate = self.timeline.is_none_or(|timeline| {
            timeline.spine != chapter.spine || timeline.duration_ms != chapter.duration_ms
        });
        if rotate {
            *timeline_serial = timeline_serial.saturating_add(1);
            self.timeline = Some(Timeline {
                token: *timeline_serial,
                spine: chapter.spine,
                duration_ms: chapter.duration_ms,
            });
        }
    }
}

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
    const fn into_paused_op(self) -> PausedOp {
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
enum MutantAnomaly {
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
    mutant: MutantAnomaly,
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

    fn bugged(&self, bug: Bug) -> bool {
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

    const fn session(&self) -> Option<&Session> {
        match &self.transport {
            Transport::Idle(_) => None,
            Transport::Loading(s) => Some(&s.session),
            Transport::Playing(s) => Some(s),
            Transport::UserPaused(s) => Some(&s.session),
            Transport::FocusPaused(s) => Some(&s.session),
            Transport::SeekPaused(s) => Some(&s.session),
        }
    }

    fn session_mut(&mut self) -> Option<&mut Session> {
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

    fn current_duration(&self) -> u64 {
        self.chapter()
            .map(|chapter| chapter.duration_ms)
            .or_else(|| self.timeline().map(|timeline| timeline.duration_ms))
            .unwrap_or(0)
    }

    fn start_seek(&mut self, request: u64, target: Anchor) -> Vec<Command> {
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

    fn start_switch(&mut self, voice: String, speed: u32, target: Anchor) -> Vec<Command> {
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
    fn settle_session(&self, session: Session, underlying: UnderlyingPause) -> Transport {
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

    fn play(&mut self, request: u64, target: Anchor, count: usize, duration_ms: u64) -> Transition {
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

    fn pause(&mut self) -> Transition {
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

    fn resume(&mut self) -> Transition {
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

    fn resume_session(&self, session: Session) -> Transport {
        if session.chapter.is_some() || self.confirmed.is_some() {
            Transport::Playing(session)
        } else {
            Transport::Loading(LoadingState {
                session,
                work: LoadingWork::AwaitingChapter,
            })
        }
    }

    fn stop(&mut self) -> Transition {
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

    fn switch_voice(&mut self, voice: String, speed: u32) -> Transition {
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

    fn set_speed(&mut self, voice: &str, speed: u32) -> Transition {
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

    fn set_sleep(&mut self, timer: SleepTimer) -> Transition {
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

    fn media_play_pause(&mut self) -> Transition {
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

    fn skip_chapter(&mut self, forward: bool) -> Transition {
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

    fn noisy_route(&mut self) -> Transition {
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

    fn background(&mut self) -> Transition {
        // Background playback continues under the platform's foreground
        // service; losing visibility is not a transport decision.
        self.backgrounded = true;
        Transition::accepted(Vec::new())
    }

    fn foreground(&mut self) -> Transition {
        // Returning to the foreground never starts playback. Only an explicit
        // Resume or a focus regain that followed an automatic focus pause can.
        self.backgrounded = false;
        Transition::accepted(Vec::new())
    }

    fn focus_context(&self) -> focus::FocusContext {
        focus::FocusContext {
            phase: self.phase(),
            user_paused: self.is_user_paused(),
            paused_during_loading: self.paused_during_loading(),
            media_pause_during_loading: self.media_pause_during_loading(),
            focus_lost: self.focus() == Focus::Lost,
            resume_after_focus: self.resume_after_focus(),
            paused_by_focus: self.is_paused_by_focus(),
            focus_held: self.focus() == Focus::Held,
        }
    }

    fn focus_lost(&mut self) -> Transition {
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

    fn focus_gain(&mut self) -> Transition {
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

    fn chapter_ended(&mut self, duration_ms: u64) -> Transition {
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

    fn player_fact(&mut self, fact: &PlayerFact) -> Transition {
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

#[cfg(test)]
mod sim;
#[cfg(test)]
mod tests;
