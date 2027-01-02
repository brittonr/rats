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
    assert!(!resume.contains("decision == null ? \"none\""), "{resume}");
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
