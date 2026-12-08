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
mod tests {
    use super::{
        EVENT_PREVIOUS, EVENT_READ_HERE, EVENT_RESTART, EVENT_RESUME, EVENT_RETRY, EVENT_SCRUB,
        EVENT_SEEK, EVENT_TRANSPORT_FAILED, NO_FAILED_SEEK, PreviousContext, ReadHereContext,
        ResumeAction, RetryContext, ScrubAction, ScrubContext, SeekContext, SentenceContext,
        TransportContext, decide, read_here, resume, retry, scrub, transport_failed,
    };
    use crate::narration::{Anchor, Phase};

    fn packed_seek(phase: Phase) -> SeekContext {
        SeekContext {
            available: true,
            phase,
            target: Anchor::new(2, 3, 4),
            seek_ms: -1,
            chapter_spine: 2,
            chapter_has_lines: true,
            first_block: 2,
            first_start: 10,
            line_found: true,
            system_voice: false,
            confirmed: true,
            timeline: true,
        }
    }

    #[test]
    fn paused_seek_publishes_paused_and_keeps_the_timeline() {
        let decision = decide(packed_seek(Phase::Paused));
        assert!(decision.accepted);
        assert!(decision.reuse);
        assert!(decision.paused);
        assert!(!decision.play_requested);
        assert!(!decision.request_sentence_start);
        assert_eq!(decision.phase, Phase::Paused);
        assert!(decision.keep_timeline);
    }

    #[test]
    fn playing_seek_loads_and_requests_playback() {
        let decision = decide(SeekContext {
            phase: Phase::Playing,
            target: Anchor::new(4, 0, 0),
            ..packed_seek(Phase::Playing)
        });
        assert!(decision.accepted);
        assert!(!decision.reuse);
        assert!(!decision.paused);
        assert!(decision.play_requested);
        assert_eq!(decision.phase, Phase::Loading);
    }

    #[test]
    fn a_sentence_seek_refines_to_the_sentence_start() {
        let decision = decide(SeekContext {
            seek_ms: -2,
            ..packed_seek(Phase::Playing)
        });
        assert!(decision.accepted);
        assert!(decision.request_sentence_start);
    }

    #[test]
    fn a_pack_reuses_only_an_in_part_destination() {
        let context = SeekContext {
            target: Anchor::new(2, 1, 0),
            first_block: 2,
            first_start: 100,
            line_found: false,
            ..packed_seek(Phase::Playing)
        };
        let outside = decide(context);
        assert!(!outside.reuse);
        let system = decide(SeekContext {
            system_voice: true,
            ..context
        });
        assert!(system.reuse);
    }

    #[test]
    fn an_inactive_command_is_rejected_with_a_reason() {
        let value: serde_json::Value = serde_json::from_str(&super::decide_json(
            &serde_json::json!({
                "event": EVENT_SEEK,
                "phase": "stopped",
                "available": false,
            })
            .to_string(),
        ))
        .expect("decision is JSON");
        assert_eq!(value["accepted"], false);
        assert!(value["error"].as_str().is_some());
    }

    #[test]
    fn retry_requires_a_paused_session_with_the_active_token() {
        assert!(retry(RetryContext {
            phase: Phase::Paused,
            retry_available: true,
            token_matches: true,
        }));
        for context in [
            RetryContext {
                phase: Phase::Playing,
                retry_available: true,
                token_matches: true,
            },
            RetryContext {
                phase: Phase::Paused,
                retry_available: false,
                token_matches: true,
            },
            RetryContext {
                phase: Phase::Paused,
                retry_available: true,
                token_matches: false,
            },
        ] {
            assert!(!retry(context));
        }
    }

    #[test]
    fn resume_prefers_the_interrupted_continuation() {
        assert_eq!(
            resume(super::ResumeContext {
                continuation_interrupted: true,
                retry_available: true,
            }),
            ResumeAction::Continuation
        );
        assert_eq!(
            resume(super::ResumeContext {
                continuation_interrupted: false,
                retry_available: true,
            }),
            ResumeAction::Retry
        );
        assert_eq!(
            resume(super::ResumeContext {
                continuation_interrupted: false,
                retry_available: false,
            }),
            ResumeAction::None
        );
    }

    #[test]
    fn interrupted_transport_keeps_the_confirmed_clock() {
        let seek = transport_failed(TransportContext {
            seek_origin: true,
            continuation: false,
            seek_ms: 1234,
        });
        assert!(seek.preserve);
        assert_eq!(seek.failed_seek_ms, 1234);
        assert!(!seek.continuation_interrupted);
        let continuation = transport_failed(TransportContext {
            seek_origin: false,
            continuation: true,
            seek_ms: 1234,
        });
        assert!(continuation.preserve);
        assert_eq!(continuation.failed_seek_ms, NO_FAILED_SEEK);
        assert!(continuation.continuation_interrupted);
        let stopped = transport_failed(TransportContext {
            seek_origin: false,
            continuation: false,
            seek_ms: 1234,
        });
        assert!(!stopped.preserve);
        let bridge: serde_json::Value = serde_json::from_str(&super::decide_json(
            &serde_json::json!({
                "event": EVENT_TRANSPORT_FAILED,
                "seek_origin": false,
                "continuation": false,
                "seek_ms": 1234,
            })
            .to_string(),
        ))
        .expect("decision is JSON");
        assert_eq!(bridge["action"], "continue");
        assert_eq!(bridge["preserve"], false);
        let preserved: serde_json::Value = serde_json::from_str(&super::decide_json(
            &serde_json::json!({
                "event": EVENT_TRANSPORT_FAILED,
                "seek_origin": true,
                "continuation": false,
                "seek_ms": 1234,
            })
            .to_string(),
        ))
        .expect("decision is JSON");
        assert_eq!(preserved["action"], "preserve");
        assert_eq!(
            preserved["commands"],
            serde_json::json!([
                "pause-transport",
                "clear-focus-resume",
                "release-wake-lock",
                "abandon-focus",
                "emit-paused",
                "update-session",
                "update-notification",
            ])
        );
    }

    #[test]
    fn read_here_settles_a_pending_seek_before_pausing() {
        let seeking = read_here(ReadHereContext {
            preparing_seek: true,
            paused: false,
        });
        assert!(seeking.stop);
        assert!(!seeking.emit_paused);
        let paused = read_here(ReadHereContext {
            preparing_seek: false,
            paused: true,
        });
        assert!(!paused.stop);
        assert!(paused.emit_paused);
    }

    #[test]
    fn restart_and_previous_resolve_offsets() {
        let sentence = SentenceContext {
            chapter: true,
            active_line: true,
            phase: Phase::Playing,
        };
        let restarted = super::restart(sentence, 3, 4, 5);
        assert!(restarted.accepted);
        assert_eq!(
            (restarted.spine, restarted.block, restarted.offset),
            (3, 4, 5)
        );
        let prior = super::previous(PreviousContext {
            sentence,
            spine: 3,
            line_count: 4,
            active_index: 2,
            previous_block: 4,
            previous_start: 5,
            prior_sentence: false,
            prior_spine: 0,
            prior_block: 0,
            prior_offset: 0,
        });
        assert!(prior.accepted);
        assert_eq!((prior.spine, prior.block, prior.offset), (3, 4, 5));
        let first = super::previous(PreviousContext {
            sentence,
            spine: 3,
            line_count: 4,
            active_index: 0,
            previous_block: 0,
            previous_start: 0,
            prior_sentence: true,
            prior_spine: 2,
            prior_block: 8,
            prior_offset: 9,
        });
        assert!(first.accepted);
        assert_eq!((first.spine, first.block, first.offset), (2, 8, 9));
        let none = super::previous(PreviousContext {
            sentence,
            spine: 3,
            line_count: 4,
            active_index: 0,
            previous_block: 0,
            previous_start: 0,
            prior_sentence: false,
            prior_spine: 0,
            prior_block: 0,
            prior_offset: 0,
        });
        assert!(!none.accepted);
    }

    #[test]
    fn malformed_requests_never_seek() {
        let bogus_phase = serde_json::json!({ "event": "seek", "phase": "bogus" }).to_string();
        let bogus_event = serde_json::json!({ "event": "bogus", "phase": "playing" }).to_string();
        for request in ["{", bogus_phase.as_str(), bogus_event.as_str()] {
            let value: serde_json::Value =
                serde_json::from_str(&super::decide_json(request)).expect("decision is JSON");
            assert!(value.get("error").is_some(), "{value}");
            assert!(
                value.get("accepted").is_none() || value["accepted"] == false,
                "{value}"
            );
        }
    }

    #[test]
    fn a_scrub_resolves_a_sentence_part_or_chapter_time() {
        let base = ScrubContext {
            token_matches: true,
            timeline: true,
            duration_ms: 60_000,
            position_ms: 30_000,
            timeline_spine: 2,
            chapter_spine: 2,
            chapter: true,
            part_covers: true,
            line_found: true,
            line_block: 7,
            line_start: 900,
            live_spine: 2,
            live_block: 5,
            live_offset: 50,
        };
        let sentence = scrub(base);
        assert_eq!(sentence.action, ScrubAction::Sentence);
        assert_eq!(sentence.target, Anchor::new(2, 7, 900));
        assert_eq!(sentence.seek_ms, 30_000);
        let part = scrub(ScrubContext {
            part_covers: false,
            line_found: false,
            ..base
        });
        assert_eq!(part.action, ScrubAction::Text);
        assert_eq!(part.target, Anchor::new(2, 5, 50));
        let other = scrub(ScrubContext {
            live_spine: 1,
            part_covers: false,
            line_found: false,
            ..base
        });
        assert_eq!(other.target, Anchor::new(2, 0, 0));
        let clamped = scrub(ScrubContext {
            position_ms: 90_000,
            ..base
        });
        assert_eq!(clamped.seek_ms, 60_000);
        assert_eq!(
            scrub(ScrubContext {
                token_matches: false,
                ..base
            })
            .action,
            ScrubAction::Rejected
        );
        assert_eq!(
            scrub(ScrubContext {
                timeline: false,
                ..base
            })
            .action,
            ScrubAction::Rejected
        );
    }

    #[test]
    fn every_event_round_trips_through_the_bridge() {
        let requests = [
            serde_json::json!({
                "event": EVENT_SEEK,
                "phase": "paused",
                "available": true,
                "spine": 2,
                "block": 3,
                "offset": 4,
                "seek_ms": -1,
                "chapter_spine": 2,
                "chapter_has_lines": true,
                "first_block": 2,
                "first_start": 10,
                "line_found": true,
                "system_voice": false,
                "confirmed": true,
                "timeline": true,
            }),
            serde_json::json!({
                "event": EVENT_RETRY,
                "phase": "paused",
                "retry_available": true,
                "token_matches": true,
            }),
            serde_json::json!({
                "event": EVENT_RESUME,
                "continuation_interrupted": false,
                "retry_available": true,
            }),
            serde_json::json!({
                "event": EVENT_TRANSPORT_FAILED,
                "seek_origin": true,
                "continuation": false,
                "seek_ms": 42,
            }),
            serde_json::json!({
                "event": EVENT_READ_HERE,
                "preparing_seek": false,
                "paused": true,
            }),
            serde_json::json!({
                "event": EVENT_RESTART,
                "phase": "playing",
                "chapter": true,
                "active_line": true,
                "spine": 3,
                "block": 4,
                "start": 5,
            }),
            serde_json::json!({
                "event": EVENT_PREVIOUS,
                "phase": "paused",
                "chapter": true,
                "active_line": true,
                "spine": 3,
                "line_count": 2,
                "active_index": 1,
                "previous_block": 4,
                "previous_start": 5,
            }),
            serde_json::json!({
                "event": EVENT_SCRUB,
                "token_matches": true,
                "timeline": true,
                "duration_ms": 60_000,
                "position_ms": 30_000,
                "timeline_spine": 2,
                "chapter": false,
                "live_spine": 2,
            }),
        ];
        for request in requests {
            let raw = super::decide_json(&request.to_string());
            let value: serde_json::Value = serde_json::from_str(&raw).expect("decision is JSON");
            assert!(value.get("error").is_none(), "{raw}");
        }
    }

    #[test]
    fn java_seek_methods_forward_and_hold_no_decision_branch() {
        let java = include_str!("../../android/AudioService.java");
        let body = |signature: &str| {
            let start = java.find(signature).expect("method exists");
            let body = &java[start..];
            let end = body.find("\n    }\n").expect("method body ends");
            &body[..end]
        };
        let seek = body(
            "private void seekTo(int spine, int block, int offset, long request, long seekMs,",
        );
        assert!(seek.contains("requestSeekDecision("), "{seek}");
        assert!(!seek.contains("seekMs < 0"), "{seek}");
        assert!(!seek.contains("paused ? Phase.PAUSED"), "{seek}");
        let retry = body("private void commandRetrySeek(JSONObject command)");
        assert!(retry.contains("requestRetrySeekDecision("), "{retry}");
        assert!(!retry.contains("phase == Phase.PAUSED"), "{retry}");
        let transport = body(
            "private void onChapter(long serial, int spine, int block, int offset, long seekMs,",
        );
        assert!(
            transport.contains("requestTransportSeekDecision("),
            "{transport}"
        );
        assert!(transport.contains("optString(\"action\""), "{transport}");
        assert!(
            !transport.contains("decision != null && decision.optBoolean(\"preserve\""),
            "{transport}"
        );
        assert!(
            !transport.contains("seekOrigin == null ? NO_FAILED_SEEK"),
            "{transport}"
        );
        assert!(
            !transport.contains("optLong(\"failed_seek_ms\", NO_FAILED_SEEK)"),
            "{transport}"
        );
        for mutation in [
            "phase = Phase.PAUSED",
            "playRequested = false",
            "resumeAfterFocus = false",
            "pausedByFocus = false",
            "releaseWakeLock()",
            "abandonFocus()",
            "emitState(",
            "updateSessionState()",
            "updateNotification()",
        ] {
            assert!(
                !transport.contains(mutation),
                "onChapter mutates {mutation}: {transport}"
            );
        }
        let commands = body("private boolean executeTransportCommands(JSONArray commands)");
        for command in [
            "pause-transport",
            "clear-focus-resume",
            "release-wake-lock",
            "abandon-focus",
            "emit-paused",
            "update-session",
            "update-notification",
        ] {
            assert!(
                commands.contains(command),
                "missing transport command {command}: {commands}"
            );
        }
        let read_here = body("private void readHere()");
        assert!(
            read_here.contains("requestReadHereSeekDecision()"),
            "{read_here}"
        );
        assert!(!read_here.contains("preparingSeek()"), "{read_here}");
        let resume = body("private void resumeInternal(boolean user)");
        assert!(resume.contains("requestResumeSeekDecision()"), "{resume}");
        assert!(!resume.contains("continuationInterrupted)"), "{resume}");
        assert!(
            !resume.contains("failedSeekMs != NO_FAILED_SEEK"),
            "{resume}"
        );
        assert!(
            !resume.contains("decision == null ? \"none\""),
            "{resume}"
        );
        let restart = body("private void restartSentence()");
        assert!(
            restart.contains("requestRestartSeekDecision()"),
            "{restart}"
        );
        assert!(!restart.contains("canRestartSentence()"), "{restart}");
        let previous = body("private void previousSentence()");
        assert!(
            previous.contains("requestPreviousSeekDecision()"),
            "{previous}"
        );
        assert!(!previous.contains("chapter.lines.indexOf"), "{previous}");
        let scrub =
            body("private void commandSeekChapterTime(long positionMs, boolean tokenMatches)");
        assert!(scrub.contains("requestScrubSeekDecision("), "{scrub}");
        assert!(!scrub.contains("hasChapterTimeline()"), "{scrub}");
        assert!(!scrub.contains("AudioCues.partAt"), "{scrub}");
    }
}
