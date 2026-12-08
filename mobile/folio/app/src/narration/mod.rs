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

use std::fmt;

pub(crate) mod focus;
pub(crate) mod media;
pub(crate) mod rollover;
pub(crate) mod route;
pub(crate) mod seek;
pub(crate) mod sleep;
pub(crate) mod voice;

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

/// Complete narration state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Narration {
    /// Published transport phase.
    pub phase: Phase,
    /// Whether a playback session is active.
    pub active: bool,
    /// A user (or timer) Pause that a later Resume/Play must clear.
    pub user_paused: bool,
    /// Audio focus.
    pub focus: Focus,
    /// The current pause came from focus loss.
    pub paused_by_focus: bool,
    /// Focus regain should resume.
    pub resume_after_focus: bool,
    /// A seek began while paused and has not settled.
    pub paused_seek: bool,
    /// A user Resume is waiting for the pending seek to settle.
    pub resume_after_seek: bool,
    /// Unconfirmed position request.
    pub pending_seek: Option<Seek>,
    /// Failed seek awaiting an explicit retry.
    pub failed_seek: Option<FailedSeek>,
    /// Last confirmed audible position.
    pub confirmed: Option<Anchor>,
    /// Cursor the reader may display.
    pub visible: Option<Anchor>,
    /// Request identity that produced the visible cursor.
    pub confirmed_request: u64,
    /// Confirmed chapter metadata.
    pub chapter: Option<Chapter>,
    /// Last retained chapter count.
    pub chapter_count: usize,
    /// Spine of a continuation being prepared.
    pub continuation_spine: Option<usize>,
    /// Published seekable timeline.
    pub timeline: Option<Timeline>,
    /// Serial for timeline tokens.
    pub timeline_serial: u64,
    /// Serial for load/seek identities.
    pub request_serial: u64,
    /// Load in flight.
    pub pending_load: Option<PendingLoad>,
    /// Voice switch in flight or deferred.
    pub pending_switch: Option<Switch>,
    /// The switch waits for the pending seek.
    pub switch_deferred: bool,
    /// A switch was requested while a seek was pending.
    pub switch_requested_during_seek: bool,
    /// Pulse set on the transition that reselected the current voice.
    pub reselect_seen: bool,
    /// Current player voice.
    pub voice: String,
    /// Current speed in hundredths.
    pub speed: u32,
    /// Armed sleep timer.
    pub sleep: SleepTimer,
    /// A pause request arrived while the chapter was loading.
    pub paused_during_loading: bool,
    /// A media toggle paused narration while the chapter was loading.
    pub media_pause_during_loading: bool,
    /// Rollover keeping the previous timeline published.
    pub rollover: Option<Rollover>,
    /// Read here settled the narration session.
    pub read_here: bool,
    /// Pulse set when focus regain resumed playback.
    pub focus_resume_seen: bool,
    /// Pulse set when a sleep timer expired.
    pub sleep_expired_seen: bool,
    /// Whether the application is in the background.
    pub backgrounded: bool,
    /// Injected historical bug, or `None` for the fixed model.
    pub bug: Option<Bug>,
}

impl Default for Narration {
    fn default() -> Self {
        Self {
            phase: Phase::Stopped,
            active: false,
            user_paused: false,
            focus: Focus::Held,
            paused_by_focus: false,
            resume_after_focus: false,
            paused_seek: false,
            resume_after_seek: false,
            pending_seek: None,
            failed_seek: None,
            confirmed: None,
            visible: None,
            confirmed_request: 0,
            chapter: None,
            chapter_count: 0,
            continuation_spine: None,
            timeline: None,
            timeline_serial: 0,
            request_serial: 0,
            pending_load: None,
            pending_switch: None,
            switch_deferred: false,
            switch_requested_during_seek: false,
            reselect_seen: false,
            voice: "lantern".to_string(),
            speed: 100,
            sleep: SleepTimer::Off,
            paused_during_loading: false,
            media_pause_during_loading: false,
            rollover: None,
            read_here: false,
            focus_resume_seen: false,
            sleep_expired_seen: false,
            backgrounded: false,
            bug: None,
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

    /// Spine a skip is based on.
    #[must_use]
    pub fn navigation_base(&self) -> Option<usize> {
        if self.bugged(Bug::LoadingSkipsUnavailable) {
            let loaded = self.chapter?;
            return Some(loaded.spine);
        }
        if let Some(chapter) = self.chapter {
            Some(chapter.spine)
        } else if let Some(confirmed) = self.confirmed {
            Some(confirmed.spine)
        } else {
            self.continuation_spine
        }
    }

    /// Whether a chapter skip in one direction is available.
    #[must_use]
    pub fn can_skip(&self, forward: bool) -> bool {
        if !matches!(
            self.phase,
            Phase::Loading | Phase::Playing | Phase::Paused
        ) || self.chapter_count == 0
        {
            return false;
        }
        let Some(base) = self.navigation_base() else {
            return false;
        };
        if forward {
            base + 1 < self.chapter_count
        } else {
            base > 0
        }
    }

    /// Independently recomputes whether a skip invariant expects availability.
    #[must_use]
    pub fn skip_expected(&self, forward: bool) -> bool {
        if !self.active
            || !matches!(
                self.phase,
                Phase::Loading | Phase::Playing | Phase::Paused
            )
            || self.chapter_count == 0
        {
            return false;
        }
        let base = self
            .chapter
            .map(|chapter| chapter.spine)
            .or_else(|| self.confirmed.map(|anchor| anchor.spine))
            .or(self.continuation_spine);
        let Some(base) = base else {
            return false;
        };
        if forward {
            base + 1 < self.chapter_count
        } else {
            base > 0
        }
    }

    fn current_duration(&self) -> u64 {
        self.chapter
            .map(|chapter| chapter.duration_ms)
            .or_else(|| self.timeline.map(|timeline| timeline.duration_ms))
            .unwrap_or(0)
    }

    fn prepare_timeline(&mut self, chapter: Chapter) {
        if chapter.duration_ms == 0 {
            self.timeline = None;
            return;
        }
        let rotate = self.timeline.is_none_or(|timeline| {
            timeline.spine != chapter.spine || timeline.duration_ms != chapter.duration_ms
        });
        if rotate {
            self.timeline_serial = self.timeline_serial.saturating_add(1);
            self.timeline = Some(Timeline {
                token: self.timeline_serial,
                spine: chapter.spine,
                duration_ms: chapter.duration_ms,
            });
        }
    }

    fn start_seek(&mut self, request: u64, target: Anchor) -> Vec<Command> {
        // A seek owns the destination and retires an in-flight load/switch.
        self.pending_load = None;
        self.rollover = None;
        self.pending_switch = None;
        self.switch_deferred = false;
        self.switch_requested_during_seek = false;
        self.failed_seek = None;
        self.pending_seek = Some(Seek { request, target });
        self.paused_seek = self.user_paused || self.phase == Phase::Paused;
        self.resume_after_seek = false;
        self.phase = if self.paused_seek {
            if self.bugged(Bug::PausedSeekPublishesLoading) {
                Phase::Loading
            } else {
                Phase::Paused
            }
        } else {
            Phase::Loading
        };
        vec![Command::Seek {
            request,
            target,
            count: self.chapter_count,
            duration_ms: self.current_duration(),
        }]
    }

    fn start_switch(&mut self, voice: String, speed: u32, target: Anchor) -> Vec<Command> {
        self.pending_switch = Some(Switch {
            voice: voice.clone(),
            speed,
            target,
        });
        self.switch_deferred = false;
        self.switch_requested_during_seek = false;
        vec![Command::PrepareSwitch {
            voice,
            speed,
            target,
            count: self.chapter_count,
            duration_ms: self.current_duration(),
        }]
    }

    fn settle_phase(&mut self) {
        if self.active
            && !self.user_paused
            && !self.paused_during_loading
            && !self.media_pause_during_loading
            && self.focus == Focus::Held
            && !self.paused_by_focus
            && self.pending_seek.is_none()
            && self.failed_seek.is_none()
        {
            self.phase = if self.chapter.is_some() || self.confirmed.is_some() {
                Phase::Playing
            } else {
                Phase::Loading
            };
        } else if self.active {
            self.phase = Phase::Paused;
        } else {
            self.phase = Phase::Stopped;
        }
    }

    /// Applies one message.
    pub fn update(&mut self, message: &Message) -> Transition {
        self.reselect_seen = false;
        self.focus_resume_seen = false;
        self.sleep_expired_seen = false;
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
        self.reselect_seen = false;
        self.focus_resume_seen = false;
        self.sleep_expired_seen = false;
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
        self.active = true;
        self.user_paused = false;
        self.paused_during_loading = false;
        self.media_pause_during_loading = false;
        self.paused_by_focus = false;
        self.resume_after_focus = false;
        self.resume_after_seek = false;
        self.read_here = false;
        self.failed_seek = None;
        self.pending_seek = None;
        self.paused_seek = false;
        if let Some(chapter) = self.chapter
            && chapter.spine == target.spine
            && self.pending_load.is_none()
        {
            self.confirmed = Some(target);
            self.visible = Some(target);
            self.confirmed_request = request;
            self.settle_phase();
            return Transition::accepted(Vec::new());
        }
        let count = if count == 0 { self.chapter_count } else { count };
        self.request_serial = self.request_serial.saturating_add(1);
        if let Some(chapter) = self.chapter
            && chapter.spine != target.spine
        {
            self.rollover = Some(Rollover {
                from: chapter.spine,
                to: target.spine,
            });
        }
        self.chapter = None;
        self.pending_load = Some(PendingLoad {
            load: Load {
                request,
                target,
                count,
                duration_ms,
            },
            reason: LoadReason::Play,
        });
        self.continuation_spine = Some(target.spine);
        self.chapter_count = count.max(self.chapter_count);
        self.phase = Phase::Loading;
        Transition::accepted(vec![Command::Load {
            request,
            target,
            count,
            duration_ms,
        }])
    }

    fn pause(&mut self) -> Transition {
        self.user_paused = true;
        self.resume_after_focus = false;
        self.paused_by_focus = false;
        self.resume_after_seek = false;
        self.paused_during_loading = false;
        self.media_pause_during_loading = false;
        if self.active {
            self.phase = Phase::Paused;
        } else {
            self.phase = Phase::Stopped;
        }
        if self.focus == Focus::Lost {
            Transition::accepted(vec![Command::AbandonFocus])
        } else {
            Transition::accepted(Vec::new())
        }
    }

    fn resume(&mut self) -> Transition {
        self.user_paused = false;
        self.paused_during_loading = false;
        self.media_pause_during_loading = false;
        self.paused_by_focus = false;
        self.resume_after_focus = false;
        self.failed_seek = None;
        if self.pending_seek.is_some() {
            self.resume_after_seek = true;
            self.phase = Phase::Paused;
        } else if self.pending_load.is_some() {
            self.phase = Phase::Loading;
        } else if self.chapter.is_some() || self.confirmed.is_some() {
            self.phase = Phase::Playing;
        } else {
            self.phase = if self.active {
                Phase::Loading
            } else {
                Phase::Stopped
            };
        }
        Transition::accepted(Vec::new())
    }

    fn stop(&mut self) -> Transition {
        self.active = false;
        self.user_paused = false;
        self.paused_by_focus = false;
        self.resume_after_focus = false;
        self.resume_after_seek = false;
        self.pending_seek = None;
        self.failed_seek = None;
        self.paused_seek = false;
        self.pending_load = None;
        self.pending_switch = None;
        self.switch_deferred = false;
        self.switch_requested_during_seek = false;
        self.rollover = None;
        self.chapter = None;
        self.chapter_count = 0;
        self.continuation_spine = None;
        self.timeline = None;
        self.sleep = SleepTimer::Off;
        self.paused_during_loading = false;
        self.media_pause_during_loading = false;
        self.read_here = false;
        self.phase = Phase::Stopped;
        Transition::accepted(Vec::new())
    }

    fn user_seek(&mut self, request: u64, target: Anchor) -> Transition {
        if !self.active {
            return Transition::rejected();
        }
        if self.pending_seek == Some(Seek { request, target })
            || (self.pending_seek.is_none()
                && self.confirmed == Some(target)
                && self.failed_seek.is_none())
        {
            return Transition::rejected();
        }
        Transition::accepted(self.start_seek(request, target))
    }

    fn retry_seek(&mut self) -> Transition {
        let Some(failed) = self.failed_seek.take() else {
            return Transition::rejected();
        };
        self.pending_seek = Some(Seek {
            request: failed.token,
            target: failed.target,
        });
        self.paused_seek = true;
        self.resume_after_seek = false;
        self.phase = Phase::Paused;
        Transition::accepted(vec![Command::RetrySeek {
            token: failed.token,
            target: failed.target,
            count: self.chapter_count,
            duration_ms: self.current_duration(),
        }])
    }

    fn read_here_message(&mut self) -> Transition {
        self.read_here = true;
        self.active = false;
        self.user_paused = true;
        self.paused_by_focus = false;
        self.resume_after_focus = false;
        self.resume_after_seek = false;
        self.pending_load = None;
        self.rollover = None;
        self.switch_deferred = false;
        self.switch_requested_during_seek = false;
        self.sleep = SleepTimer::Off;
        self.paused_during_loading = false;
        self.media_pause_during_loading = false;
        if !self.bugged(Bug::ReadHereKeepsPendingSeek) {
            self.pending_seek = None;
            self.failed_seek = None;
            self.pending_switch = None;
            self.paused_seek = false;
        } else {
            // The historical service stopped the player but never retired the
            // unconfirmed load, so a late reply could still move the cursor.
            self.paused_seek = false;
        }
        self.phase = if self.chapter.is_some() || self.confirmed.is_some() {
            Phase::Paused
        } else {
            Phase::Stopped
        };
        Transition::accepted(Vec::new())
    }

    fn switch_voice(&mut self, voice: String, speed: u32) -> Transition {
        if voice == self.voice {
            self.reselect_seen = true;
            self.speed = speed;
            if !self.bugged(Bug::ReselectKeepsPendingSwitch) {
                self.pending_switch = None;
                self.switch_deferred = false;
                self.switch_requested_during_seek = false;
            }
            return Transition::accepted(Vec::new());
        }
        let Some(target) = self.confirmed.or_else(|| {
            self.chapter
                .map(|chapter| Anchor::new(chapter.spine, 0, 0))
        }) else {
            self.pending_switch = Some(Switch {
                voice,
                speed,
                target: Anchor::new(0, 0, 0),
            });
            self.switch_deferred = true;
            return Transition::accepted(Vec::new());
        };
        if self.pending_seek.is_some() {
            self.pending_switch = Some(Switch {
                voice,
                speed,
                target,
            });
            self.switch_deferred = true;
            self.switch_requested_during_seek = true;
            if self.bugged(Bug::SwitchClearsPendingSeek) {
                self.pending_seek = None;
                self.failed_seek = None;
                self.paused_seek = false;
                self.switch_deferred = false;
                self.switch_requested_during_seek = true;
                let voice = self
                    .pending_switch
                    .as_ref()
                    .map_or_else(|| "lantern".to_string(), |switch| switch.voice.clone());
                return Transition::accepted(vec![Command::PrepareSwitch {
                    voice,
                    speed,
                    target,
                    count: self.chapter_count,
                    duration_ms: self.current_duration(),
                }]);
            }
            return Transition::accepted(Vec::new());
        }
        if self.pending_load.is_some() || self.chapter.is_none() {
            self.pending_switch = Some(Switch {
                voice,
                speed,
                target,
            });
            self.switch_deferred = true;
            return Transition::accepted(Vec::new());
        }
        Transition::accepted(self.start_switch(voice, speed, target))
    }

    fn set_speed(&mut self, voice: &str, speed: u32) -> Transition {
        if voice == self.voice {
            self.speed = speed;
        }
        if let Some(pending) = self.pending_switch.as_mut()
            && pending.voice == voice
        {
            pending.speed = speed;
        }
        Transition::accepted(Vec::new())
    }

    fn set_sleep(&mut self, timer: SleepTimer) -> Transition {
        self.sleep = timer;
        if timer == SleepTimer::Off {
            Transition::accepted(vec![Command::CancelSleep])
        } else {
            Transition::accepted(vec![Command::Sleep(timer)])
        }
    }

    fn media_play_pause(&mut self) -> Transition {
        match self.phase {
            Phase::Loading => {
                self.media_pause_during_loading = true;
                self.resume_after_focus = false;
                if self.bugged(Bug::LoadingPlayStartsOnDelivery) {
                    self.user_paused = false;
                    self.phase = Phase::Loading;
                } else {
                    self.user_paused = true;
                    self.phase = Phase::Paused;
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
                        self.chapter_count,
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
            .timeline
            .map(|timeline| timeline.spine)
            .or_else(|| self.confirmed.map(|anchor| anchor.spine))
            .unwrap_or(spine);
        self.rollover = Some(Rollover { from, to: spine });
        self.chapter = None;
        self.continuation_spine = Some(spine);
        self.pending_load = Some(PendingLoad {
            load: Load {
                request,
                target,
                count: self.chapter_count,
                duration_ms: self.current_duration(),
            },
            reason: LoadReason::Skip,
        });
        self.phase = if self.user_paused || self.paused_seek {
            Phase::Paused
        } else {
            Phase::Loading
        };
        Transition::accepted(vec![Command::Load {
            request,
            target,
            count: self.chapter_count,
            duration_ms: self.current_duration(),
        }])
    }

    fn noisy_route(&mut self) -> Transition {
        if self.active && matches!(self.phase, Phase::Playing | Phase::Loading) {
            self.user_paused = true;
            self.paused_by_focus = false;
            self.resume_after_focus = false;
            self.phase = Phase::Paused;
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
            phase: self.phase,
            user_paused: self.user_paused,
            paused_during_loading: self.paused_during_loading,
            media_pause_during_loading: self.media_pause_during_loading,
            focus_lost: self.focus == Focus::Lost,
            resume_after_focus: self.resume_after_focus,
            paused_by_focus: self.paused_by_focus,
            focus_held: self.focus == Focus::Held,
        }
    }

    fn focus_lost(&mut self) -> Transition {
        let decision = focus::decide(self.focus_context(), focus::FocusChange::TransientLoss);
        self.focus = if decision.focus_held {
            Focus::Held
        } else {
            Focus::Lost
        };
        self.resume_after_focus = decision.resume_after_focus;
        if decision.pause {
            self.paused_by_focus = decision.paused_by_focus;
            self.phase = Phase::Paused;
        }
        Transition::accepted(Vec::new())
    }

    fn focus_gain(&mut self) -> Transition {
        let decision = focus::decide(self.focus_context(), focus::FocusChange::Gain);
        let was_lost = self.focus == Focus::Lost;
        let resumed = if self.bugged(Bug::FocusResumesAfterUserPause) {
            was_lost && self.chapter.is_some()
        } else {
            decision.resume
        };
        self.focus = if decision.focus_held {
            Focus::Held
        } else {
            Focus::Lost
        };
        if resumed {
            self.phase = if self.pending_load.is_some() {
                Phase::Loading
            } else {
                Phase::Playing
            };
            self.focus_resume_seen = true;
        }
        self.paused_by_focus = false;
        self.resume_after_focus = false;
        Transition::accepted(Vec::new())
    }

    fn chapter_ended(&mut self, duration_ms: u64) -> Transition {
        let Some(chapter) = self.chapter else {
            return Transition::rejected();
        };
        if !self.active || chapter.spine + 1 >= chapter.count {
            return Transition::rejected();
        }
        let to = chapter.spine + 1;
        self.rollover = Some(Rollover {
            from: chapter.spine,
            to,
        });
        if self.bugged(Bug::RolloverDropsTimeline) {
            self.timeline = None;
        }
        self.chapter = None;
        self.continuation_spine = Some(to);
        self.request_serial = self.request_serial.saturating_add(1);
        let request = self.request_serial;
        let target = Anchor::new(to, 0, 0);
        self.pending_load = Some(PendingLoad {
            load: Load {
                request,
                target,
                count: chapter.count,
                duration_ms,
            },
            reason: LoadReason::Rollover,
        });
        self.phase = if self.user_paused || self.paused_seek {
            Phase::Paused
        } else {
            Phase::Loading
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
        let Some(pending) = self.pending_load else {
            return Transition::rejected();
        };
        if pending.load.request != request {
            return Transition::rejected();
        }
        self.pending_load = None;
        match outcome {
            Outcome::Completed => {
                let chapter = Chapter {
                    spine: target.spine,
                    count,
                    duration_ms,
                };
                self.chapter = Some(chapter);
                self.chapter_count = count;
                self.continuation_spine = None;
                self.rollover = None;
                self.confirmed = Some(target);
                self.visible = Some(target);
                self.confirmed_request = request;
                self.prepare_timeline(chapter);
                let playback_allowed = self.active
                    && !self.user_paused
                    && !self.paused_during_loading
                    && (!self.media_pause_during_loading
                        || self.bugged(Bug::LoadingPlayStartsOnDelivery))
                    && self.focus == Focus::Held
                    && !self.paused_by_focus;
                self.phase = if playback_allowed {
                    Phase::Playing
                } else if self.active {
                    Phase::Paused
                } else {
                    Phase::Stopped
                };
                if let Some(pending_switch) = self.pending_switch.clone()
                    && self.pending_seek.is_none()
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
                self.rollover = None;
                self.phase = if self.active {
                    Phase::Paused
                } else {
                    Phase::Stopped
                };
                Transition::accepted(Vec::new())
            }
        }
    }

    fn seek_result(&mut self, request: u64, target: Anchor, outcome: &Outcome) -> Transition {
        let Some(pending) = self.pending_seek else {
            return Transition::rejected();
        };
        if pending.request != request {
            return Transition::rejected();
        }
        match outcome {
            Outcome::Completed => {
                self.pending_seek = None;
                self.failed_seek = None;
                self.confirmed = Some(target);
                self.visible = Some(target);
                self.confirmed_request = request;
                if self.chapter.is_none() {
                    self.chapter = Some(Chapter {
                        spine: target.spine,
                        count: self.chapter_count,
                        duration_ms: self.current_duration(),
                    });
                }
                let was_paused_seek = self.paused_seek;
                self.paused_seek = false;
                if let Some(pending_switch) = self.pending_switch.clone()
                    && self.switch_deferred
                {
                    return Transition::accepted(self.start_switch(
                        pending_switch.voice,
                        pending_switch.speed,
                        target,
                    ));
                }
                if was_paused_seek && !self.resume_after_seek {
                    self.phase = Phase::Paused;
                } else {
                    self.resume_after_seek = false;
                    self.settle_phase();
                }
                Transition::accepted(Vec::new())
            }
            Outcome::Failed { .. } | Outcome::Cancelled | Outcome::Superseded => {
                self.pending_seek = None;
                self.paused_seek = false;
                self.resume_after_seek = false;
                self.switch_requested_during_seek = false;
                self.switch_deferred = false;
                if matches!(outcome, Outcome::Failed { .. }) {
                    self.failed_seek = Some(FailedSeek {
                        token: request,
                        target,
                    });
                    self.phase = Phase::Paused;
                } else {
                    self.phase = if self.active {
                        Phase::Paused
                    } else {
                        Phase::Stopped
                    };
                }
                if let Some(pending_switch) = self.pending_switch.clone() {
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
        let Some(pending) = self.pending_switch.clone() else {
            return Transition::rejected();
        };
        if pending.voice != voice {
            return Transition::rejected();
        }
        match outcome {
            Outcome::Completed => {
                self.voice = voice.to_string();
                self.speed = speed;
                self.pending_switch = None;
                self.switch_deferred = false;
                self.switch_requested_during_seek = false;
                // A voice switch preserves the confirmed position.
                if self.confirmed.is_none() {
                    self.confirmed = Some(target);
                    self.visible = Some(target);
                }
                Transition::accepted(Vec::new())
            }
            Outcome::Failed { .. } | Outcome::Cancelled | Outcome::Superseded => {
                self.pending_switch = None;
                self.switch_deferred = false;
                self.switch_requested_during_seek = false;
                Transition::accepted(Vec::new())
            }
        }
    }

    fn sleep_result(&mut self, timer: SleepTimer, outcome: &Outcome) -> Transition {
        if self.sleep != timer || !matches!(outcome, Outcome::Completed) {
            return Transition::rejected();
        }
        self.sleep = SleepTimer::Off;
        self.sleep_expired_seen = true;
        self.user_paused = true;
        self.paused_by_focus = false;
        self.resume_after_focus = false;
        self.phase = Phase::Paused;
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
