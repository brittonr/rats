//! Core narration domain types, anchors, timelines, and session state.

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
    pub(super) fn current_duration(&self) -> u64 {
        self.chapter
            .map(|chapter| chapter.duration_ms)
            .or_else(|| self.timeline.map(|timeline| timeline.duration_ms))
            .unwrap_or(0)
    }

    pub(super) fn prepare_timeline(&mut self, chapter: Chapter, timeline_serial: &mut u64) {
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

