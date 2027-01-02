//! Pure voice-switch and playback-speed decisions shared with the shell.
//!
//! `AudioService.java` forwards the live session facts, the requested voice and
//! speed, and the prepared candidate here through the JNI bridge. The returned
//! decision is the only place that decides whether a switch begins a fresh
//! session, reselects the current voice, prepares a replacement narrator,
//! retries or fails a commit, and how a speed edit reaches the pending switch.

use super::Phase;

/// Wire event for a voice selection.
pub const EVENT_SWITCH: &str = "switch";
/// Wire event for a speed edit on the live or pending voice.
pub const EVENT_SPEED: &str = "speed";
/// Wire event that normalizes one speed value.
pub const EVENT_CLAMP: &str = "clamp";
/// Wire event for starting a prepared voice request.
pub const EVENT_PREPARE: &str = "prepare";
/// Wire event for committing a prepared voice.
pub const EVENT_COMMIT: &str = "commit";
/// Wire event for choosing the anchor a switch retry addresses.
pub const EVENT_RETRY_ANCHOR: &str = "retry-anchor";
/// Wire event for validating a prepared voice candidate.
pub const EVENT_CANDIDATE: &str = "candidate";

/// Lowest selectable speed in hundredths.
pub const MIN_SPEED: u32 = 25;
/// Highest selectable speed in hundredths.
pub const MAX_SPEED: u32 = 400;

/// Normalizes one requested speed, keeping the fallback for missing or invalid
/// values.
#[must_use]
pub fn normalize_speed(value: f64, fallback: u32) -> u32 {
    if value.is_finite() && value > 0.0 {
        let scaled = (value * 100.0).round();
        if scaled <= f64::from(MIN_SPEED) {
            MIN_SPEED
        } else if scaled >= f64::from(MAX_SPEED) {
            MAX_SPEED
        } else {
            scaled as u32
        }
    } else {
        fallback
    }
}

/// Platform facts for one voice selection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchContext {
    /// The command addresses the live book.
    pub same_file: bool,
    /// Published phase.
    pub phase: Phase,
    /// The command selects the current voice.
    pub same_voice: bool,
    /// The command selects the current server.
    pub same_server: bool,
    /// A switch is already wanted.
    pub switch_wanted: bool,
    /// A previous switch failed.
    pub switch_error: bool,
    /// Requested speed in whole units, or `NaN` when absent.
    pub speed: f64,
    /// Current speed in hundredths.
    pub fallback: u32,
}

/// What a voice selection does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchAction {
    /// Start a fresh session because the live playback is not for this book.
    Begin,
    /// Reselect the current voice and apply the speed.
    Reselect,
    /// Prepare the requested voice.
    Switch,
}

impl SwitchAction {
    /// Stable wire spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Begin => "begin",
            Self::Reselect => "reselect",
            Self::Switch => "switch",
        }
    }
}

/// Result of one voice selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwitchDecision {
    /// Action the service executes.
    pub action: SwitchAction,
    /// Normalized speed in hundredths.
    pub speed: u32,
    /// The reselect changes a visible switch state.
    pub changed: bool,
}

/// Decides one voice selection.
#[must_use]
pub fn select_voice(context: SwitchContext) -> SwitchDecision {
    let speed = normalize_speed(context.speed, context.fallback);
    let live = context.same_file
        && matches!(
            context.phase,
            Phase::Loading | Phase::Playing | Phase::Paused
        );
    if !live {
        return SwitchDecision {
            action: SwitchAction::Begin,
            speed,
            changed: false,
        };
    }
    if context.same_voice && context.same_server {
        return SwitchDecision {
            action: SwitchAction::Reselect,
            speed,
            changed: context.switch_wanted || context.switch_error,
        };
    }
    SwitchDecision {
        action: SwitchAction::Switch,
        speed,
        changed: false,
    }
}

/// Platform facts for one speed edit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeedContext {
    /// The command addresses the live book.
    pub file_matches: bool,
    /// The command targets the current voice.
    pub voice_matches: bool,
    /// A switch is already wanted.
    pub switch_wanted: bool,
    /// The command targets the pending switch voice.
    pub switch_target_matches: bool,
    /// Requested speed in whole units, or `NaN` when absent.
    pub speed: f64,
    /// Current speed in hundredths.
    pub current: u32,
    /// Pending switch speed in hundredths.
    pub switch_speed: u32,
}

/// Result of one speed edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeedDecision {
    /// The command belongs to this book.
    pub accepted: bool,
    /// Apply the normalized speed to the live voice.
    pub apply: bool,
    /// Normalized speed for the live voice.
    pub speed: u32,
    /// Keep the pending switch speed in sync.
    pub update_switch: bool,
    /// Normalized speed for the pending switch.
    pub switch_speed: u32,
}

/// Decides how one speed edit is applied.
#[must_use]
pub fn speed(context: SpeedContext) -> SpeedDecision {
    SpeedDecision {
        accepted: context.file_matches,
        apply: context.file_matches && context.voice_matches,
        speed: normalize_speed(context.speed, context.current),
        update_switch: context.file_matches
            && context.switch_wanted
            && context.switch_target_matches,
        switch_speed: normalize_speed(context.speed, context.switch_speed),
    }
}

/// Facts for starting a prepared switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrepareContext {
    /// A seek waits for its chapter.
    pub preparing_seek: bool,
    /// A continuation owns the destination.
    pub continuation: bool,
}

/// Decides whether the prepared switch starts now.
#[must_use]
pub fn prepare(context: PrepareContext) -> bool {
    !context.preparing_seek && !context.continuation
}

/// Readiness of the candidate, switch token, and commit anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommitCandidate {
    /// Missing candidate, stale token, or missing confirmed anchor.
    Invalid,
    /// Candidate, switch token, and confirmed anchor are all present and valid.
    Ready,
}

/// Who currently owns the playback destination ahead of a switch commit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DestinationOwner {
    /// The voice switch may commit at the current destination.
    Switch,
    /// A chapter continuation owns the destination.
    Continuation,
    /// The chapter-end sleep timer holds the next chapter.
    NextChapterAfterSleep,
    /// The chapter-end sleep timer stops at a different spine.
    SleepChapterEndElsewhere,
}

/// Whether the prepared candidate covers the commit anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CandidateCoverage {
    /// The candidate covers the commit anchor.
    Covered,
    /// The candidate does not cover the anchor and no chapter is loaded.
    UncoveredWithoutChapter,
    /// The candidate does not cover the anchor while a chapter is loaded.
    UncoveredInChapter {
        /// Number of retries already spent.
        retries_spent: u32,
    },
}

/// Whether a system-voice candidate must wait for TTS readiness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TtsCommitReadiness {
    /// Ready to commit immediately.
    Ready,
    /// Keep the candidate until text-to-speech is ready.
    DeferTts,
}

/// Facts for committing a prepared switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommitContext {
    /// Readiness of the candidate, switch token, and confirmed anchor.
    pub candidate: CommitCandidate,
    /// Who currently owns the playback destination.
    pub destination: DestinationOwner,
    /// Whether the candidate covers the commit anchor.
    pub coverage: CandidateCoverage,
    /// Whether a system-voice candidate must defer until TTS is ready.
    pub readiness: TtsCommitReadiness,
}

/// What a prepared switch commit does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommitAction {
    /// Drop the stale candidate and clear the pending switch.
    Drop,
    /// Keep the pending switch for a later destination.
    Hold,
    /// Retry the preparation at the retry anchor.
    Retry,
    /// Report that the voice has no audio at the current passage.
    Fail,
    /// Keep the candidate until text-to-speech is ready.
    Defer,
    /// Commit the prepared candidate.
    Commit,
}

impl CommitAction {
    /// Stable wire spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Drop => "drop",
            Self::Hold => "hold",
            Self::Retry => "retry",
            Self::Fail => "fail",
            Self::Defer => "defer",
            Self::Commit => "commit",
        }
    }
}

/// Decides one prepared-switch commit.
#[must_use]
pub fn commit(context: CommitContext) -> CommitAction {
    if context.candidate == CommitCandidate::Invalid {
        return CommitAction::Drop;
    }
    if context.destination != DestinationOwner::Switch {
        return CommitAction::Hold;
    }
    match context.coverage {
        CandidateCoverage::UncoveredWithoutChapter => CommitAction::Drop,
        CandidateCoverage::UncoveredInChapter { retries_spent } => {
            if retries_spent < 1 {
                CommitAction::Retry
            } else {
                CommitAction::Fail
            }
        }
        CandidateCoverage::Covered => match context.readiness {
            TtsCommitReadiness::DeferTts => CommitAction::Defer,
            TtsCommitReadiness::Ready => CommitAction::Commit,
        },
    }
}

/// What a prepared voice candidate does after the platform fetch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CandidateAction {
    /// Drop a stale candidate or one owned by a continuation.
    Drop,
    /// Report that the candidate cannot be used.
    Fail,
    /// Keep the candidate for the current anchor.
    Accept,
}

impl CandidateAction {
    /// Stable wire spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Drop => "drop",
            Self::Fail => "fail",
            Self::Accept => "accept",
        }
    }
}

/// Whether a fetched voice candidate still belongs to the active switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CandidateDelivery {
    /// Candidate token no longer matches the live switch.
    StaleToken,
    /// A continuation owns the destination.
    SupersededByContinuation,
    /// Candidate matches the live switch and no continuation owns the destination.
    Live,
}

/// Whether a parsed chapter payload contains prepared audio cues.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CueAvailability {
    /// At least one cue is present.
    Present,
    /// No cues were produced; carries any chapter-reported error message.
    Empty {
        /// Error reported by the parsed chapter, if non-empty.
        error: String,
    },
}

/// Result of fetching and parsing the prepared voice candidate payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CandidatePayload {
    /// Platform preparation failed before producing a chapter.
    Failed(String),
    /// Chapter payload failed to parse.
    Unparsed,
    /// Chapter payload parsed cleanly.
    Parsed {
        /// Availability of prepared cues in the parsed chapter.
        cues: CueAvailability,
    },
}

/// Target voice engine and, for system voices, its TTS readiness and activity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceEngine {
    /// Packed / server-synthesized audio voice.
    Pack,
    /// Platform TTS engine with no downloaded English voice installed.
    SystemUnavailable,
    /// Platform TTS engine still initializing.
    SystemInitializing,
    /// Platform TTS engine ready and not currently speaking.
    SystemReadyIdle,
    /// Platform TTS engine ready and currently speaking.
    SystemReadySpeaking,
}

/// Facts about a prepared voice candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateContext {
    /// Published phase.
    pub phase: Phase,
    /// Whether the candidate belongs to the active switch and destination.
    pub delivery: CandidateDelivery,
    /// Result of fetching and parsing the chapter payload.
    pub payload: CandidatePayload,
    /// Target voice engine and TTS state.
    pub engine: VoiceEngine,
    /// End anchor of the currently active spoken line, if one exists.
    pub active_line: Option<super::Anchor>,
    /// Confirmed live anchor.
    pub live_anchor: super::Anchor,
}

/// When an accepted candidate attempts its first commit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CandidateCommit {
    /// Commit at the confirmed live anchor.
    NowLive,
    /// Commit at the active line's end.
    NowLine,
    /// Wait for text-to-speech readiness.
    DeferTts,
    /// Keep the candidate for a later playback boundary.
    Wait,
}

impl CandidateCommit {
    /// Stable wire spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NowLive => "now-live",
            Self::NowLine => "now-line",
            Self::DeferTts => "defer-tts",
            Self::Wait => "wait",
        }
    }
}

/// Result of one prepared voice candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateDecision {
    /// Action the service executes.
    pub action: CandidateAction,
    /// Failure text for [`CandidateAction::Fail`].
    pub message: Option<String>,
    /// When an accepted candidate attempts its first commit.
    pub commit: CandidateCommit,
    /// Anchor for [`CandidateCommit::NowLine`].
    pub anchor: super::Anchor,
}

/// Decides whether a prepared candidate may be committed.
#[must_use]
pub fn candidate(context: &CandidateContext) -> CandidateDecision {
    let wait = |action, message| CandidateDecision {
        action,
        message,
        commit: CandidateCommit::Wait,
        anchor: super::Anchor::new(0, 0, 0),
    };
    if context.delivery != CandidateDelivery::Live || context.phase == Phase::Stopped {
        return wait(CandidateAction::Drop, None);
    }
    let cues = match &context.payload {
        CandidatePayload::Failed(failure) => {
            return wait(CandidateAction::Fail, Some(failure.clone()));
        }
        CandidatePayload::Unparsed => {
            return wait(
                CandidateAction::Fail,
                Some("cannot read the new voice".to_owned()),
            );
        }
        CandidatePayload::Parsed { cues } => cues,
    };
    if context.engine == VoiceEngine::SystemUnavailable {
        return wait(
            CandidateAction::Fail,
            Some("no downloaded English voice is installed".to_owned()),
        );
    }
    if let CueAvailability::Empty { error } = cues {
        let message = if error.is_empty() {
            "the new voice has no prepared audio".to_owned()
        } else {
            error.clone()
        };
        return wait(CandidateAction::Fail, Some(message));
    }
    let live = context.live_anchor;
    let (commit, anchor) = if matches!(context.phase, Phase::Paused | Phase::Loading) {
        (CandidateCommit::NowLive, live)
    } else {
        match context.engine {
            VoiceEngine::SystemReadyIdle => match context.active_line {
                Some(line_anchor) => (CandidateCommit::NowLine, line_anchor),
                None => (CandidateCommit::DeferTts, live),
            },
            VoiceEngine::SystemReadySpeaking => (CandidateCommit::DeferTts, live),
            VoiceEngine::Pack
            | VoiceEngine::SystemInitializing
            | VoiceEngine::SystemUnavailable => (CandidateCommit::Wait, live),
        }
    };
    CandidateDecision {
        action: CandidateAction::Accept,
        message: None,
        commit,
        anchor,
    }
}

/// Facts for the anchor a switch retry addresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetryAnchorContext {
    /// Published phase.
    pub phase: Phase,
    /// The target voice is the platform engine.
    pub system_voice: bool,
    /// The next speech anchor exists.
    pub next_speech: bool,
    /// Next speech anchor.
    pub next: super::Anchor,
    /// Confirmed live anchor.
    pub live: super::Anchor,
}

/// Chooses the anchor a switch retry addresses.
#[must_use]
pub fn retry_anchor(context: RetryAnchorContext) -> super::Anchor {
    if context.phase != Phase::Paused && context.system_voice && context.next_speech {
        context.next
    } else {
        context.live
    }
}

#[path = "voice_json.rs"]
mod json;
pub use json::decide_json;

#[cfg(test)]
#[path = "voice_tests.rs"]
mod tests;
