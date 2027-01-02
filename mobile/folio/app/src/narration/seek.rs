//! Pure seek, retry, and sentence-navigation decisions shared with the shell.
//!
//! `AudioService.java` forwards the published phase, the reusable chapter
//! facts, and the requested position here through the JNI bridge. The returned
//! decision is the only place that decides whether a seek is accepted, whether
//! a chapter can be reused, what phase is published, and whether a retry or a
//! Read here handoff is allowed.

use super::Phase;

/// Wire event for a seek command.
pub const EVENT_SEEK: &str = "seek";
/// Wire event for an explicit retry of a failed seek.
pub const EVENT_RETRY: &str = "retry";
/// Wire event for the load choice after an explicit Play or Resume.
pub const EVENT_RESUME: &str = "resume";
/// Wire event for an interrupted chapter transport.
pub const EVENT_TRANSPORT_FAILED: &str = "transport-failed";
/// Wire event for a Read here handoff.
pub const EVENT_READ_HERE: &str = "read-here";
/// Wire event for restarting the active sentence.
pub const EVENT_RESTART: &str = "restart";
/// Wire event for moving to the previous sentence.
pub const EVENT_PREVIOUS: &str = "previous";
/// Wire event for a media-session timeline scrub.
pub const EVENT_SCRUB: &str = "scrub";

/// Stored value that means no failed seek is available.
pub const NO_FAILED_SEEK: i64 = i64::MIN;

// The service sends `SEEK_BY_TEXT` (-1), `SEEK_BY_SENTENCE` (-2), and stored
// failure times. Only the text sentinel keeps the exact locator.
const SEEK_BY_TEXT: i64 = -1;

/// Platform facts for one seek request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeekContext {
    /// The service has an active session for the command's book.
    pub available: bool,
    /// Published transport phase.
    pub phase: Phase,
    /// Requested destination.
    pub target: super::Anchor,
    /// Negative when the destination resolves through the locator.
    pub seek_ms: i64,
    /// Confirmed chapter spine, or `-1` when no chapter is loaded.
    pub chapter_spine: i64,
    /// The confirmed chapter has sentence cues.
    pub chapter_has_lines: bool,
    /// Block of the first confirmed cue.
    pub first_block: usize,
    /// Byte offset of the first confirmed cue.
    pub first_start: usize,
    /// The requested destination resolves inside the confirmed chapter.
    pub line_found: bool,
    /// The current voice is the platform text-to-speech engine.
    pub system_voice: bool,
    /// A confirmed anchor exists.
    pub confirmed: bool,
    /// A seekable chapter timeline is published.
    pub timeline: bool,
}

/// Result of one seek request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeekDecision {
    /// Whether the service may seek.
    pub accepted: bool,
    /// Reuse the loaded chapter instead of loading another part.
    pub reuse: bool,
    /// The seek started while paused.
    pub paused: bool,
    /// Start playback when the destination is ready.
    pub play_requested: bool,
    /// Refine the destination to the sentence start.
    pub request_sentence_start: bool,
    /// Phase to publish for the seek.
    pub phase: Phase,
    /// Keep the confirmed seekable timeline until the destination is ready.
    pub keep_timeline: bool,
}

/// Decides one seek request.
#[must_use]
pub fn decide(context: SeekContext) -> SeekDecision {
    let paused = context.phase == Phase::Paused;
    let same_chapter = context.chapter_spine == i64::try_from(context.target.spine).unwrap_or(-1);
    let in_part = context.chapter_has_lines
        && same_chapter
        && (context.target.block > context.first_block
            || context.target.block == context.first_block
                && context.target.offset >= context.first_start)
        && context.line_found;
    let reuse = context.available
        && context.seek_ms < 0
        && context.chapter_has_lines
        && (context.system_voice || in_part);
    SeekDecision {
        accepted: context.available,
        reuse,
        paused,
        play_requested: !paused,
        request_sentence_start: context.seek_ms != SEEK_BY_TEXT,
        phase: if paused {
            Phase::Paused
        } else {
            Phase::Loading
        },
        keep_timeline: (context.confirmed || reuse) && context.timeline,
    }
}

/// Sentence state shared by restart and previous-sentence decisions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SentenceContext {
    /// A chapter is loaded.
    pub chapter: bool,
    /// A confirmed active line exists.
    pub active_line: bool,
    /// Published phase.
    pub phase: Phase,
}

/// Result of sentence navigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SentenceDecision {
    /// Whether the destination is available.
    pub accepted: bool,
    /// Destination spine.
    pub spine: usize,
    /// Destination block.
    pub block: usize,
    /// Destination byte offset.
    pub offset: usize,
}

impl SentenceDecision {
    /// A rejected navigation.
    #[must_use]
    pub const fn rejected() -> Self {
        Self {
            accepted: false,
            spine: 0,
            block: 0,
            offset: 0,
        }
    }
}

/// Decides whether the active sentence can restart.
#[must_use]
pub fn can_restart(context: SentenceContext) -> bool {
    context.chapter
        && context.active_line
        && matches!(context.phase, Phase::Playing | Phase::Paused)
}

/// Decides a sentence restart at the confirmed line start.
#[must_use]
pub fn restart(
    context: SentenceContext,
    spine: usize,
    block: usize,
    start: usize,
) -> SentenceDecision {
    if !can_restart(context) {
        return SentenceDecision::rejected();
    }
    SentenceDecision {
        accepted: true,
        spine,
        block,
        offset: start,
    }
}

/// Previous-sentence input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreviousContext {
    /// Sentence state shared with a restart.
    pub sentence: SentenceContext,
    /// Confirmed chapter spine.
    pub spine: usize,
    /// Number of confirmed cues.
    pub line_count: usize,
    /// Index of the active line, or `-1`.
    pub active_index: i64,
    /// Block of the preceding confirmed cue.
    pub previous_block: usize,
    /// Byte offset of the preceding confirmed cue.
    pub previous_start: usize,
    /// A previous sentence from the preceding part exists.
    pub prior_sentence: bool,
    /// Spine of the prior sentence when it exists.
    pub prior_spine: usize,
    /// Block of the prior sentence when it exists.
    pub prior_block: usize,
    /// Byte offset of the prior sentence when it exists.
    pub prior_offset: usize,
}

/// Decides whether the previous sentence is available and where it starts.
#[must_use]
pub fn previous(context: PreviousContext) -> SentenceDecision {
    if !can_restart(context.sentence) || context.line_count == 0 {
        return SentenceDecision::rejected();
    }
    if context.active_index > 0 {
        return SentenceDecision {
            accepted: true,
            spine: context.spine,
            block: context.previous_block,
            offset: context.previous_start,
        };
    }
    if context.active_index == 0 && context.prior_sentence {
        return SentenceDecision {
            accepted: true,
            spine: context.prior_spine,
            block: context.prior_block,
            offset: context.prior_offset,
        };
    }
    SentenceDecision::rejected()
}

/// A retry request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetryContext {
    /// Published phase.
    pub phase: Phase,
    /// A failed seek is stored.
    pub retry_available: bool,
    /// The command token matches the active load.
    pub token_matches: bool,
}

/// Decides whether an explicit retry executes.
#[must_use]
pub fn retry(context: RetryContext) -> bool {
    context.phase == Phase::Paused && context.retry_available && context.token_matches
}

/// Post-Play load choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResumeContext {
    /// A continuation was interrupted.
    pub continuation_interrupted: bool,
    /// A failed seek is stored.
    pub retry_available: bool,
}

/// Which stored destination an explicit Play or Resume retries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResumeAction {
    /// Resume the interrupted continuation.
    Continuation,
    /// Retry the failed seek.
    Retry,
    /// Load from the requested locator.
    None,
}

impl ResumeAction {
    /// Stable wire spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Continuation => "continuation",
            Self::Retry => "retry",
            Self::None => "none",
        }
    }
}

/// Decides the stored destination for an explicit Play or Resume.
#[must_use]
pub const fn resume(context: ResumeContext) -> ResumeAction {
    if context.continuation_interrupted {
        ResumeAction::Continuation
    } else if context.retry_available {
        ResumeAction::Retry
    } else {
        ResumeAction::None
    }
}

/// Interrupted transport facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransportContext {
    /// A seek origin is confirmed.
    pub seek_origin: bool,
    /// A continuation is being prepared.
    pub continuation: bool,
    /// Seek time that failed.
    pub seek_ms: i64,
}

/// Result of an interrupted transport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransportDecision {
    /// Preserve the confirmed clock instead of the unconfirmed target.
    pub preserve: bool,
    /// Stored failed seek time.
    pub failed_seek_ms: i64,
    /// The interrupted destination was a continuation.
    pub continuation_interrupted: bool,
}

/// Decides how an interrupted transport is stored.
#[must_use]
pub const fn transport_failed(context: TransportContext) -> TransportDecision {
    TransportDecision {
        preserve: context.seek_origin || context.continuation,
        failed_seek_ms: if context.seek_origin {
            context.seek_ms
        } else {
            NO_FAILED_SEEK
        },
        continuation_interrupted: context.continuation,
    }
}

/// Read here facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadHereContext {
    /// A seek is waiting for its chapter.
    pub preparing_seek: bool,
    /// The service was already paused.
    pub paused: bool,
}

/// Result of a Read here handoff.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadHereDecision {
    /// Retire the unconfirmed load instead of pausing at its destination.
    pub stop: bool,
    /// Acknowledge the handoff while already paused.
    pub emit_paused: bool,
}

/// Decides a Read here handoff.
#[must_use]
pub const fn read_here(context: ReadHereContext) -> ReadHereDecision {
    ReadHereDecision {
        stop: context.preparing_seek,
        emit_paused: !context.preparing_seek && context.paused,
    }
}

/// Facts for one media-session timeline scrub.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrubContext {
    /// The command token addresses the published timeline.
    pub token_matches: bool,
    /// A seekable chapter timeline is published.
    pub timeline: bool,
    /// Published chapter duration in milliseconds.
    pub duration_ms: u64,
    /// Requested chapter time in milliseconds.
    pub position_ms: i64,
    /// Spine the timeline addresses.
    pub timeline_spine: usize,
    /// Confirmed chapter spine, used with `chapter`.
    pub chapter_spine: usize,
    /// A chapter with parts is loaded.
    pub chapter: bool,
    /// A prepared part covers the clamped time.
    pub part_covers: bool,
    /// A confirmed cue resolves at the clamped time.
    pub line_found: bool,
    /// Block of the resolved cue.
    pub line_block: usize,
    /// Byte offset of the resolved cue start.
    pub line_start: usize,
    /// Confirmed live anchor spine.
    pub live_spine: usize,
    /// Confirmed live anchor block.
    pub live_block: usize,
    /// Confirmed live anchor byte offset.
    pub live_offset: usize,
}

/// What a timeline scrub does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrubAction {
    /// Seek to the resolved sentence start.
    Sentence,
    /// Seek by chapter time.
    Text,
    /// The scrub does not address the live timeline.
    Rejected,
}

impl ScrubAction {
    /// Stable wire spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sentence => "sentence",
            Self::Text => "text",
            Self::Rejected => "none",
        }
    }
}

/// Result of one timeline scrub.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrubDecision {
    /// Action the service executes.
    pub action: ScrubAction,
    /// Destination anchor.
    pub target: super::Anchor,
    /// Clamped chapter time for [`ScrubAction::Text`].
    pub seek_ms: i64,
}

/// Decides one media-session timeline scrub.
#[must_use]
pub fn scrub(context: ScrubContext) -> ScrubDecision {
    if !context.token_matches || !context.timeline {
        return ScrubDecision {
            action: ScrubAction::Rejected,
            target: super::Anchor::new(0, 0, 0),
            seek_ms: 0,
        };
    }
    let limit = i64::try_from(context.duration_ms).unwrap_or(i64::MAX);
    let seek_ms = context.position_ms.clamp(0, limit);
    if context.chapter && context.part_covers && context.line_found {
        return ScrubDecision {
            action: ScrubAction::Sentence,
            target: super::Anchor::new(
                context.chapter_spine,
                context.line_block,
                context.line_start,
            ),
            seek_ms,
        };
    }
    let same_chapter = context.live_spine == context.timeline_spine;
    ScrubDecision {
        action: ScrubAction::Text,
        target: super::Anchor::new(
            context.timeline_spine,
            if same_chapter { context.live_block } else { 0 },
            if same_chapter { context.live_offset } else { 0 },
        ),
        seek_ms,
    }
}

/// Decides a seek request from the Android service's JSON request.
#[must_use]
pub fn decide_json(input: &str) -> String {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(input) else {
        return error_json("invalid seek request");
    };
    let Some(event) = value.get("event").and_then(serde_json::Value::as_str) else {
        return error_json("unknown seek event");
    };
    match event {
        EVENT_SEEK => seek_json(&value),
        EVENT_RETRY => retry_json(&value),
        EVENT_RESUME => resume_json(&value),
        EVENT_TRANSPORT_FAILED => transport_json(&value),
        EVENT_READ_HERE => read_here_json(&value),
        EVENT_RESTART => restart_json(&value),
        EVENT_PREVIOUS => previous_json(&value),
        EVENT_SCRUB => scrub_json(&value),
        _ => error_json("unknown seek event"),
    }
}

fn seek_json(value: &serde_json::Value) -> String {
    let Some(phase) = phase_field(value) else {
        return error_json("unknown playback phase");
    };
    let context = SeekContext {
        available: flag_field(value, "available"),
        phase,
        target: super::Anchor::new(
            usize_field(value, "spine"),
            usize_field(value, "block"),
            usize_field(value, "offset"),
        ),
        seek_ms: i64_field(value, "seek_ms"),
        chapter_spine: i64_field(value, "chapter_spine"),
        chapter_has_lines: flag_field(value, "chapter_has_lines"),
        first_block: usize_field(value, "first_block"),
        first_start: usize_field(value, "first_start"),
        line_found: flag_field(value, "line_found"),
        system_voice: flag_field(value, "system_voice"),
        confirmed: flag_field(value, "confirmed"),
        timeline: flag_field(value, "timeline"),
    };
    let decision = decide(context);
    if !decision.accepted {
        return serde_json::json!({
            "accepted": false,
            "error": "Narration is no longer active for this book",
        })
        .to_string();
    }
    serde_json::json!({
        "accepted": true,
        "reuse": decision.reuse,
        "paused": decision.paused,
        "play_requested": decision.play_requested,
        "request_sentence_start": decision.request_sentence_start,
        "phase": decision.phase.as_str(),
        "keep_timeline": decision.keep_timeline,
    })
    .to_string()
}

fn retry_json(value: &serde_json::Value) -> String {
    let Some(phase) = phase_field(value) else {
        return error_json("unknown playback phase");
    };
    let decision = retry(RetryContext {
        phase,
        retry_available: flag_field(value, "retry_available"),
        token_matches: flag_field(value, "token_matches"),
    });
    serde_json::json!({ "accepted": decision }).to_string()
}

fn resume_json(value: &serde_json::Value) -> String {
    let action = resume(ResumeContext {
        continuation_interrupted: flag_field(value, "continuation_interrupted"),
        retry_available: flag_field(value, "retry_available"),
    });
    serde_json::json!({ "action": action.as_str() }).to_string()
}

fn transport_json(value: &serde_json::Value) -> String {
    let decision = transport_failed(TransportContext {
        seek_origin: flag_field(value, "seek_origin"),
        continuation: flag_field(value, "continuation"),
        seek_ms: i64_field(value, "seek_ms"),
    });
    let commands: &[&str] = if decision.preserve {
        &[
            "pause-transport",
            "clear-focus-resume",
            "release-wake-lock",
            "abandon-focus",
            "emit-paused",
            "update-session",
            "update-notification",
        ]
    } else {
        &[]
    };
    serde_json::json!({
        "action": if decision.preserve { "preserve" } else { "continue" },
        "preserve": decision.preserve,
        "failed_seek_ms": decision.failed_seek_ms,
        "continuation_interrupted": decision.continuation_interrupted,
        "commands": commands,
    })
    .to_string()
}

fn read_here_json(value: &serde_json::Value) -> String {
    let decision = read_here(ReadHereContext {
        preparing_seek: flag_field(value, "preparing_seek"),
        paused: flag_field(value, "paused"),
    });
    serde_json::json!({
        "stop": decision.stop,
        "emit_paused": decision.emit_paused,
    })
    .to_string()
}

fn restart_json(value: &serde_json::Value) -> String {
    let Some(phase) = phase_field(value) else {
        return error_json("unknown playback phase");
    };
    let decision = restart(
        SentenceContext {
            chapter: flag_field(value, "chapter"),
            active_line: flag_field(value, "active_line"),
            phase,
        },
        usize_field(value, "spine"),
        usize_field(value, "block"),
        usize_field(value, "start"),
    );
    sentence_response(decision)
}

fn previous_json(value: &serde_json::Value) -> String {
    let Some(phase) = phase_field(value) else {
        return error_json("unknown playback phase");
    };
    let decision = previous(PreviousContext {
        sentence: SentenceContext {
            chapter: flag_field(value, "chapter"),
            active_line: flag_field(value, "active_line"),
            phase,
        },
        spine: usize_field(value, "spine"),
        line_count: usize_field(value, "line_count"),
        active_index: i64_field(value, "active_index"),
        previous_block: usize_field(value, "previous_block"),
        previous_start: usize_field(value, "previous_start"),
        prior_sentence: flag_field(value, "prior_sentence"),
        prior_spine: usize_field(value, "prior_spine"),
        prior_block: usize_field(value, "prior_block"),
        prior_offset: usize_field(value, "prior_offset"),
    });
    sentence_response(decision)
}

fn sentence_response(decision: SentenceDecision) -> String {
    serde_json::json!({
        "accepted": decision.accepted,
        "spine": decision.spine,
        "block": decision.block,
        "offset": decision.offset,
    })
    .to_string()
}

fn scrub_json(value: &serde_json::Value) -> String {
    let decision = scrub(ScrubContext {
        token_matches: flag_field(value, "token_matches"),
        timeline: flag_field(value, "timeline"),
        duration_ms: usize_field(value, "duration_ms") as u64,
        position_ms: i64_field(value, "position_ms"),
        timeline_spine: usize_field(value, "timeline_spine"),
        chapter_spine: usize_field(value, "chapter_spine"),
        chapter: flag_field(value, "chapter"),
        part_covers: flag_field(value, "part_covers"),
        line_found: flag_field(value, "line_found"),
        line_block: usize_field(value, "line_block"),
        line_start: usize_field(value, "line_start"),
        live_spine: usize_field(value, "live_spine"),
        live_block: usize_field(value, "live_block"),
        live_offset: usize_field(value, "live_offset"),
    });
    serde_json::json!({
        "action": decision.action.as_str(),
        "spine": decision.target.spine,
        "block": decision.target.block,
        "offset": decision.target.offset,
        "seek_ms": decision.seek_ms,
    })
    .to_string()
}

fn phase_field(value: &serde_json::Value) -> Option<Phase> {
    value
        .get("phase")
        .and_then(serde_json::Value::as_str)
        .and_then(Phase::parse)
}

fn flag_field(value: &serde_json::Value, name: &str) -> bool {
    value
        .get(name)
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
}

fn usize_field(value: &serde_json::Value, name: &str) -> usize {
    value
        .get(name)
        .and_then(serde_json::Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or(0)
}

fn i64_field(value: &serde_json::Value, name: &str) -> i64 {
    value
        .get(name)
        .and_then(serde_json::Value::as_i64)
        .unwrap_or(0)
}

fn error_json(message: &str) -> String {
    serde_json::json!({ "error": message }).to_string()
}

#[cfg(test)]
#[path = "seek_tests.rs"]
mod tests;
