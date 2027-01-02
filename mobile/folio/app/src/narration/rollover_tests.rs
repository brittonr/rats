use super::{
    AdvanceContext, EVENT_ADVANCE, EVENT_ANCHOR, EVENT_CONTINUATION, EVENT_EMPTY,
    EVENT_PART_END, EVENT_RETRY_EMPTY, EVENT_SEGMENT_END, EVENT_SKIP, EmptyAction,
    EmptyContext, MAX_EMPTY_RETRIES, PartEndContext, RetryEmptyAction, RetryEmptyContext,
    SegmentContext, SkipContext, advance, continuation, continuation_anchor, empty, part_end,
    retry_empty, segment_end, skip,
};
use crate::narration::{Anchor, Phase};

fn segment() -> SegmentContext {
    SegmentContext {
        complete: false,
        spine: 2,
        count: 5,
        has_lines: true,
        last_block: 7,
        last_end: 90,
        pending_switch: false,
    }
}

#[test]
fn an_incomplete_segment_continues_at_the_last_cue_end() {
    let decision = segment_end(segment());
    assert_eq!(decision.next, Some(Anchor::new(2, 7, 90)));
    assert_eq!(decision.switch_anchor, Some(Anchor::new(2, 7, 90)));
    assert!(!decision.commit_switch);
    assert!(!decision.finish_book);
    assert!(!decision.retry_empty);
}

#[test]
fn a_complete_segment_rolls_into_the_next_chapter() {
    let decision = segment_end(SegmentContext {
        complete: true,
        ..segment()
    });
    assert_eq!(decision.next, Some(Anchor::new(3, 0, 0)));
    assert!(!decision.finish_book);
    let last = segment_end(SegmentContext {
        complete: true,
        spine: 4,
        ..segment()
    });
    assert!(last.finish_book);
    assert_eq!(last.next, None);
}

#[test]
fn an_incomplete_segment_without_cues_retries_empty() {
    let decision = segment_end(SegmentContext {
        has_lines: false,
        ..segment()
    });
    assert!(decision.retry_empty);
    assert_eq!(decision.next, None);
}

#[test]
fn a_pending_switch_commits_before_the_segment_rolls_over() {
    let decision = segment_end(SegmentContext {
        pending_switch: true,
        ..segment()
    });
    assert!(decision.commit_switch);
    assert_eq!(decision.switch_anchor, Some(Anchor::new(2, 7, 90)));
    assert_eq!(decision.next, Some(Anchor::new(2, 7, 90)));
    let empty = segment_end(SegmentContext {
        has_lines: false,
        pending_switch: true,
        ..segment()
    });
    assert!(!empty.commit_switch);
    assert_eq!(empty.switch_anchor, None);
}

#[test]
fn json_segment_and_part_end_carry_explicit_actions() {
    let segment: serde_json::Value = serde_json::from_str(&super::decide_json(
        &serde_json::json!({
            "event": EVENT_SEGMENT_END,
            "complete": true,
            "spine": 1,
            "count": 3,
        })
        .to_string(),
    ))
    .expect("decision is JSON");
    assert_eq!(segment["action"], "continue");
    assert_eq!(segment["spine"], 2);
    let finish: serde_json::Value = serde_json::from_str(&super::decide_json(
        &serde_json::json!({
            "event": EVENT_SEGMENT_END,
            "complete": true,
            "spine": 2,
            "count": 3,
        })
        .to_string(),
    ))
    .expect("decision is JSON");
    assert_eq!(finish["action"], "finish");
    let empty: serde_json::Value = serde_json::from_str(&super::decide_json(
        &serde_json::json!({
            "event": EVENT_SEGMENT_END,
            "complete": false,
            "spine": 1,
            "count": 3,
            "has_lines": false,
        })
        .to_string(),
    ))
    .expect("decision is JSON");
    assert_eq!(empty["action"], "empty");
    let part: serde_json::Value = serde_json::from_str(&super::decide_json(
        &serde_json::json!({
            "event": EVENT_PART_END,
            "part_index": 0,
            "part_count": 2,
        })
        .to_string(),
    ))
    .expect("decision is JSON");
    assert_eq!(part["action"], "play_next");
    assert_eq!(part["next"], 1);
    let last: serde_json::Value = serde_json::from_str(&super::decide_json(
        &serde_json::json!({
            "event": EVENT_PART_END,
            "part_index": 1,
            "part_count": 2,
        })
        .to_string(),
    ))
    .expect("decision is JSON");
    assert_eq!(last["action"], "finish");
    let paused: serde_json::Value = serde_json::from_str(&super::decide_json(
        &serde_json::json!({
            "event": EVENT_CONTINUATION,
            "paused": true,
        })
        .to_string(),
    ))
    .expect("decision is JSON");
    assert_eq!(paused["action"], "paused");
}

#[test]
fn an_empty_part_errors_pauses_continues_finishes_or_retries() {
    let base = EmptyContext {
        complete: false,
        spine: 2,
        count: 5,
        paused: false,
        error: false,
        retries: 0,
    };
    assert_eq!(
        empty(EmptyContext {
            error: true,
            ..base
        })
        .action,
        EmptyAction::Error
    );
    assert_eq!(
        empty(EmptyContext {
            paused: true,
            ..base
        })
        .action,
        EmptyAction::Pause
    );
    let next = empty(EmptyContext {
        complete: true,
        ..base
    });
    assert_eq!(next.action, EmptyAction::Continue);
    assert_eq!(next.next, Some(Anchor::new(3, 0, 0)));
    let finish = empty(EmptyContext {
        complete: true,
        spine: 4,
        ..base
    });
    assert_eq!(finish.action, EmptyAction::Finish);
    assert_eq!(
        empty(EmptyContext {
            retries: MAX_EMPTY_RETRIES,
            ..base
        })
        .action,
        EmptyAction::Fail
    );
    assert_eq!(empty(base).action, EmptyAction::Retry);
}

#[test]
fn empty_retry_spends_its_budget_then_fails() {
    assert_eq!(
        retry_empty(RetryEmptyContext {
            error: false,
            retries: 0,
        }),
        RetryEmptyAction::Retry
    );
    assert_eq!(
        retry_empty(RetryEmptyContext {
            error: false,
            retries: MAX_EMPTY_RETRIES,
        }),
        RetryEmptyAction::Fail
    );
    assert_eq!(
        retry_empty(RetryEmptyContext {
            error: true,
            retries: 0,
        }),
        RetryEmptyAction::Error
    );
}

#[test]
fn a_continuation_publishes_loading_only_when_playing() {
    assert!(continuation(false));
    assert!(!continuation(true));
}

#[test]
fn advancing_moves_to_the_next_sentence_or_chapter() {
    let base = AdvanceContext {
        chapter: true,
        active_line: true,
        phase: Phase::Playing,
        at_last_line: false,
        complete: false,
        spine: 2,
        count: 5,
        block: 7,
        end: 90,
    };
    let next = advance(base);
    assert!(next.accepted);
    assert_eq!(next.target, Anchor::new(2, 7, 90));
    let chapter = advance(AdvanceContext {
        at_last_line: true,
        complete: true,
        ..base
    });
    assert_eq!(chapter.target, Anchor::new(3, 0, 0));
    let last = advance(AdvanceContext {
        at_last_line: true,
        complete: true,
        spine: 4,
        ..base
    });
    assert!(!last.accepted);
    let paused = advance(AdvanceContext {
        phase: Phase::Paused,
        ..base
    });
    assert!(paused.accepted);
    let stopped = advance(AdvanceContext {
        phase: Phase::Stopped,
        ..base
    });
    assert!(!stopped.accepted);
}

#[test]
fn skipping_uses_the_confirmed_or_continuation_spine() {
    let base = SkipContext {
        phase: Phase::Playing,
        count: 5,
        confirmed_spine: 2,
        continuation_spine: -1,
        forward: true,
    };
    let next = skip(base);
    assert!(next.accepted);
    assert_eq!(next.spine, 3);
    let previous = skip(SkipContext {
        forward: false,
        ..base
    });
    assert_eq!(previous.spine, 1);
    assert!(
        !skip(SkipContext {
            confirmed_spine: 0,
            forward: false,
            ..base
        })
        .accepted
    );
    let continuation = skip(SkipContext {
        confirmed_spine: -1,
        continuation_spine: 4,
        ..base
    });
    assert_eq!(continuation.spine, 5);
    assert!(!continuation.accepted);
    assert!(
        !skip(SkipContext {
            phase: Phase::Stopped,
            ..base
        })
        .accepted
    );
}

#[test]
fn the_continuation_anchor_matches_the_segment_destination() {
    assert_eq!(continuation_anchor(segment()), Some(Anchor::new(2, 7, 90)));
    assert_eq!(
        continuation_anchor(SegmentContext {
            complete: true,
            ..segment()
        }),
        Some(Anchor::new(3, 0, 0))
    );
    assert_eq!(
        continuation_anchor(SegmentContext {
            complete: true,
            spine: 4,
            ..segment()
        }),
        None
    );
    assert_eq!(
        continuation_anchor(SegmentContext {
            has_lines: false,
            ..segment()
        }),
        None
    );
}

#[test]
fn a_completed_part_plays_the_next_one_or_finishes_the_segment() {
    let next = part_end(PartEndContext {
        part_index: 0,
        part_count: 2,
    });
    assert!(next.play_next);
    assert_eq!(next.next, 1);
    assert!(
        !part_end(PartEndContext {
            part_index: 1,
            part_count: 2,
        })
        .play_next
    );
    assert!(
        !part_end(PartEndContext {
            part_index: -1,
            part_count: 2,
        })
        .play_next
    );
}

#[test]
fn every_event_round_trips_through_the_bridge() {
    let requests = [
        serde_json::json!({
            "event": EVENT_SEGMENT_END,
            "complete": true,
            "spine": 2,
            "count": 5,
        }),
        serde_json::json!({
            "event": EVENT_EMPTY,
            "complete": false,
            "spine": 2,
            "count": 5,
            "retries": 0,
        }),
        serde_json::json!({
            "event": EVENT_RETRY_EMPTY,
            "retries": 0,
        }),
        serde_json::json!({
            "event": EVENT_CONTINUATION,
            "paused": false,
        }),
        serde_json::json!({
            "event": EVENT_ADVANCE,
            "phase": "playing",
            "chapter": true,
            "active_line": true,
            "spine": 2,
            "count": 5,
            "block": 7,
            "end": 90,
        }),
        serde_json::json!({
            "event": EVENT_SKIP,
            "phase": "playing",
            "count": 5,
            "confirmed_spine": 2,
            "continuation_spine": -1,
            "forward": true,
        }),
        serde_json::json!({
            "event": EVENT_ANCHOR,
            "complete": false,
            "spine": 2,
            "count": 5,
            "has_lines": true,
            "last_block": 7,
            "last_end": 90,
        }),
        serde_json::json!({
            "event": EVENT_PART_END,
            "part_index": 0,
            "part_count": 2,
        }),
    ];
    for request in requests {
        let raw = super::decide_json(&request.to_string());
        let value: serde_json::Value = serde_json::from_str(&raw).expect("decision is JSON");
        assert!(value.get("error").is_none(), "{raw}");
    }
}

#[test]
fn malformed_requests_never_move_the_cursor() {
    for request in [
        "{",
        &serde_json::json!({ "event": "advance", "phase": "bogus" }).to_string(),
        &serde_json::json!({ "event": "bogus" }).to_string(),
    ] {
        let value: serde_json::Value =
            serde_json::from_str(&super::decide_json(request)).expect("decision is JSON");
        assert!(value.get("error").is_some(), "{value}");
        assert!(value.get("accepted").is_none(), "{value}");
    }
}

#[test]
fn java_rollover_methods_forward_and_hold_no_decision_branch() {
    let java = include_str!("../../android/AudioService.java");
    let body = |signature: &str| {
        let start = java.find(signature).expect("method exists");
        let body = &java[start..];
        let end = body.find("\n    }\n").expect("method body ends");
        &body[..end]
    };
    let next = body("private void nextSentence()");
    assert!(next.contains("requestAdvanceDecision()"), "{next}");
    assert!(!next.contains("chapter.complete && activeLine"), "{next}");
    let can_advance = body("private boolean canAdvanceSentence()");
    assert!(
        can_advance.contains("requestAdvanceDecision()"),
        "{can_advance}"
    );
    assert!(!can_advance.contains("chapter.lastLine()"), "{can_advance}");
    let skip = body("private int adjacentChapter(int direction)");
    assert!(skip.contains("requestSkipDecision("), "{skip}");
    assert!(
        !skip.contains("spine >= 0 && spine < chapterCount"),
        "{skip}"
    );
    let finish = body("private void finishSegment(Chapter loaded)");
    assert!(finish.contains("requestSegmentEndDecision("), "{finish}");
    assert!(finish.contains("optString(\"action\""), "{finish}");
    assert!(!finish.contains("decision == null ? -1"), "{finish}");
    assert!(!finish.contains("AudioCues.continuation("), "{finish}");
    assert!(!finish.contains("switchWanted"), "{finish}");
    assert!(!finish.contains("pendingSwitch != null"), "{finish}");
    assert!(!finish.contains("continuationAnchor("), "{finish}");
    assert!(finish.contains("optBoolean(\"commit_switch\""), "{finish}");
    assert!(finish.contains("optBoolean(\"request_switch\""), "{finish}");
    let empty =
        body("private void handleEmpty(Chapter loaded, long serial, int block, int offset)");
    assert!(empty.contains("requestEmptyDecision("), "{empty}");
    assert!(!empty.contains("MAX_EMPTY_RETRIES"), "{empty}");
    let retry = body("private void retryEmpty(Chapter loaded)");
    assert!(retry.contains("requestRetryEmptyDecision("), "{retry}");
    assert!(!retry.contains("MAX_EMPTY_RETRIES"), "{retry}");
    assert!(!retry.contains("decision == null ? \"fail\""), "{retry}");
    let continuation =
        body("private void requestContinuation(int spine, int block, int offset,");
    assert!(
        continuation.contains("requestContinuationDecision()"),
        "{continuation}"
    );
    assert!(
        !continuation.contains("phase != Phase.PAUSED"),
        "{continuation}"
    );
    let anchor = body("private Anchor continuationAnchor(Chapter loaded)");
    assert!(anchor.contains("requestContinuationAnchor("), "{anchor}");
    assert!(!anchor.contains("loaded.complete"), "{anchor}");
    let part = body("private void onPartComplete(int serial, MediaPlayer completed)");
    assert!(part.contains("requestPartEndDecision("), "{part}");
    assert!(part.contains("optString(\"action\""), "{part}");
    assert!(!part.contains("decision != null &&"), "{part}");
    assert!(
        !part.contains("finished + 1 < loaded.parts.size()"),
        "{part}"
    );
    let continuation =
        body("private void requestContinuation(int spine, int block, int offset,");
    assert!(
        continuation.contains("optString(\"action\""),
        "{continuation}"
    );
    assert!(
        !continuation.contains("decision != null && decision.optBoolean(\"loading\""),
        "{continuation}"
    );
}
