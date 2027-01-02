use super::{
    CandidateAction, CandidateCommit, CandidateContext, CandidateCoverage, CandidateDelivery,
    CandidatePayload, CommitAction, CommitCandidate, CommitContext, CueAvailability,
    DestinationOwner, EVENT_CANDIDATE, EVENT_CLAMP, EVENT_COMMIT, EVENT_PREPARE,
    EVENT_RETRY_ANCHOR, EVENT_SPEED, EVENT_SWITCH, PrepareContext, RetryAnchorContext,
    SpeedContext, SwitchAction, SwitchContext, TtsCommitReadiness, VoiceEngine, candidate,
    commit, normalize_speed, prepare, retry_anchor, select_voice, speed,
};
use crate::narration::{Anchor, Phase};

fn listening() -> SwitchContext {
    SwitchContext {
        same_file: true,
        phase: Phase::Playing,
        same_voice: false,
        same_server: false,
        switch_wanted: false,
        switch_error: false,
        speed: f64::NAN,
        fallback: 100,
    }
}

#[test]
fn a_live_selection_prepares_the_requested_voice() {
    let decision = select_voice(SwitchContext {
        speed: 1.5,
        ..listening()
    });
    assert_eq!(decision.action, SwitchAction::Switch);
    assert_eq!(decision.speed, 150);
    assert!(!decision.changed);
}

#[test]
fn selecting_the_current_voice_reselects_and_reports_a_change() {
    let decision = select_voice(SwitchContext {
        same_voice: true,
        same_server: true,
        switch_wanted: true,
        ..listening()
    });
    assert_eq!(decision.action, SwitchAction::Reselect);
    assert!(decision.changed);
}

#[test]
fn a_new_book_begins_a_fresh_session() {
    let decision = select_voice(SwitchContext {
        same_file: false,
        ..listening()
    });
    assert_eq!(decision.action, SwitchAction::Begin);
}

#[test]
fn speed_is_clamped_and_keeps_the_fallback() {
    assert_eq!(normalize_speed(0.1, 100), 25);
    assert_eq!(normalize_speed(8.0, 100), 400);
    assert_eq!(normalize_speed(1.25, 100), 125);
    assert_eq!(normalize_speed(f64::NAN, 100), 100);
    assert_eq!(normalize_speed(0.0, 75), 75);
}

#[test]
fn a_speed_edit_reaches_the_current_and_pending_voice() {
    let decision = speed(SpeedContext {
        file_matches: true,
        voice_matches: true,
        switch_wanted: true,
        switch_target_matches: true,
        speed: 2.0,
        current: 100,
        switch_speed: 150,
    });
    assert!(decision.accepted);
    assert!(decision.apply);
    assert_eq!(decision.speed, 200);
    assert!(decision.update_switch);
    assert_eq!(decision.switch_speed, 200);
    let other_voice = speed(SpeedContext {
        voice_matches: false,
        ..SpeedContext {
            file_matches: true,
            voice_matches: true,
            switch_wanted: true,
            switch_target_matches: true,
            speed: 2.0,
            current: 100,
            switch_speed: 150,
        }
    });
    assert!(!other_voice.apply);
    assert_eq!(other_voice.speed, 200);
}

#[test]
fn a_switch_waits_for_a_seek_or_continuation() {
    assert!(prepare(PrepareContext {
        preparing_seek: false,
        continuation: false,
    }));
    assert!(!prepare(PrepareContext {
        preparing_seek: true,
        continuation: false,
    }));
    assert!(!prepare(PrepareContext {
        preparing_seek: false,
        continuation: true,
    }));
}

fn commit_context() -> CommitContext {
    CommitContext {
        candidate: CommitCandidate::Ready,
        destination: DestinationOwner::Switch,
        coverage: CandidateCoverage::Covered,
        readiness: TtsCommitReadiness::Ready,
    }
}

#[test]
fn a_covered_candidate_commits() {
    assert_eq!(commit(commit_context()), CommitAction::Commit);
}

#[test]
fn a_stale_candidate_is_dropped_and_a_rollover_holds() {
    assert_eq!(
        commit(CommitContext {
            candidate: CommitCandidate::Invalid,
            ..commit_context()
        }),
        CommitAction::Drop
    );
    assert_eq!(
        commit(CommitContext {
            destination: DestinationOwner::Continuation,
            ..commit_context()
        }),
        CommitAction::Hold
    );
    assert_eq!(
        commit(CommitContext {
            destination: DestinationOwner::NextChapterAfterSleep,
            ..commit_context()
        }),
        CommitAction::Hold
    );
    assert_eq!(
        commit(CommitContext {
            destination: DestinationOwner::SleepChapterEndElsewhere,
            ..commit_context()
        }),
        CommitAction::Hold
    );
}

#[test]
fn an_uncovered_candidate_retries_once_then_fails() {
    assert_eq!(
        commit(CommitContext {
            coverage: CandidateCoverage::UncoveredInChapter { retries_spent: 0 },
            ..commit_context()
        }),
        CommitAction::Retry
    );
    assert_eq!(
        commit(CommitContext {
            coverage: CandidateCoverage::UncoveredInChapter { retries_spent: 1 },
            ..commit_context()
        }),
        CommitAction::Fail
    );
    assert_eq!(
        commit(CommitContext {
            coverage: CandidateCoverage::UncoveredWithoutChapter,
            ..commit_context()
        }),
        CommitAction::Drop
    );
}

#[test]
fn a_system_voice_candidate_waits_for_tts() {
    assert_eq!(
        commit(CommitContext {
            readiness: TtsCommitReadiness::DeferTts,
            ..commit_context()
        }),
        CommitAction::Defer
    );
}

#[test]
fn a_system_retry_advances_to_the_next_speech_anchor() {
    let context = RetryAnchorContext {
        phase: Phase::Playing,
        system_voice: true,
        next_speech: true,
        next: Anchor::new(2, 3, 4),
        live: Anchor::new(1, 0, 0),
    };
    assert_eq!(retry_anchor(context), Anchor::new(2, 3, 4));
    assert_eq!(
        retry_anchor(RetryAnchorContext {
            phase: Phase::Paused,
            ..context
        }),
        Anchor::new(1, 0, 0)
    );
    assert_eq!(
        retry_anchor(RetryAnchorContext {
            system_voice: false,
            ..context
        }),
        Anchor::new(1, 0, 0)
    );
}

#[test]
fn every_event_round_trips_through_the_bridge() {
    let requests = [
        serde_json::json!({
            "event": EVENT_SWITCH,
            "phase": "playing",
            "same_file": true,
            "same_voice": false,
            "same_server": false,
            "speed": 1.5,
            "fallback": 100,
        }),
        serde_json::json!({
            "event": EVENT_SPEED,
            "file_matches": true,
            "voice_matches": true,
            "switch_wanted": true,
            "switch_target_matches": true,
            "speed": 1.5,
            "fallback": 100,
            "switch_speed": 100,
        }),
        serde_json::json!({
            "event": EVENT_CLAMP,
            "speed": 1.5,
            "fallback": 100,
        }),
        serde_json::json!({
            "event": EVENT_PREPARE,
            "preparing_seek": false,
            "continuation": false,
        }),
        serde_json::json!({
            "event": EVENT_COMMIT,
            "candidate": true,
            "token_matches": true,
            "anchor": true,
            "covers": true,
            "chapter": true,
            "switch_retry": 0,
        }),
        serde_json::json!({
            "event": EVENT_RETRY_ANCHOR,
            "phase": "playing",
            "system_voice": true,
            "next_speech": true,
            "next_spine": 2,
            "next_block": 3,
            "next_offset": 4,
            "live_spine": 1,
            "live_block": 0,
            "live_offset": 0,
        }),
        serde_json::json!({
            "event": EVENT_CANDIDATE,
            "phase": "playing",
            "token_matches": true,
            "parsed": true,
            "has_cues": true,
        }),
    ];
    for request in requests {
        let raw = super::decide_json(&request.to_string());
        let value: serde_json::Value = serde_json::from_str(&raw).expect("decision is JSON");
        assert!(value.get("error").is_none(), "{raw}");
    }
}

fn candidate_context() -> CandidateContext {
    CandidateContext {
        phase: Phase::Playing,
        delivery: CandidateDelivery::Live,
        payload: CandidatePayload::Parsed {
            cues: CueAvailability::Present,
        },
        engine: VoiceEngine::Pack,
        active_line: None,
        live_anchor: Anchor::new(1, 2, 3),
    }
}

#[test]
fn a_stale_or_continuation_candidate_is_dropped() {
    assert_eq!(
        candidate(&CandidateContext {
            delivery: CandidateDelivery::StaleToken,
            ..candidate_context()
        })
        .action,
        CandidateAction::Drop
    );
    assert_eq!(
        candidate(&CandidateContext {
            phase: Phase::Stopped,
            ..candidate_context()
        })
        .action,
        CandidateAction::Drop
    );
    assert_eq!(
        candidate(&CandidateContext {
            delivery: CandidateDelivery::SupersededByContinuation,
            ..candidate_context()
        })
        .action,
        CandidateAction::Drop
    );
}

#[test]
fn a_failed_unparsed_or_empty_candidate_reports_the_model_message() {
    let failed = candidate(&CandidateContext {
        payload: CandidatePayload::Failed("network down".to_owned()),
        ..candidate_context()
    });
    assert_eq!(failed.action, CandidateAction::Fail);
    assert_eq!(failed.message.as_deref(), Some("network down"));
    let unparsed = candidate(&CandidateContext {
        payload: CandidatePayload::Unparsed,
        ..candidate_context()
    });
    assert_eq!(
        unparsed.message.as_deref(),
        Some("cannot read the new voice")
    );
    let empty = candidate(&CandidateContext {
        payload: CandidatePayload::Parsed {
            cues: CueAvailability::Empty {
                error: "the pack is stale".to_owned(),
            },
        },
        ..candidate_context()
    });
    assert_eq!(empty.message.as_deref(), Some("the pack is stale"));
    let no_error = candidate(&CandidateContext {
        payload: CandidatePayload::Parsed {
            cues: CueAvailability::Empty {
                error: String::new(),
            },
        },
        ..candidate_context()
    });
    assert_eq!(
        no_error.message.as_deref(),
        Some("the new voice has no prepared audio")
    );
}

#[test]
fn a_system_candidate_waits_only_for_tts_initialization() {
    assert_eq!(
        candidate(&CandidateContext {
            engine: VoiceEngine::SystemUnavailable,
            ..candidate_context()
        })
        .message
        .as_deref(),
        Some("no downloaded English voice is installed")
    );
    assert_eq!(
        candidate(&CandidateContext {
            engine: VoiceEngine::SystemInitializing,
            ..candidate_context()
        })
        .action,
        CandidateAction::Accept
    );
}

#[test]
fn a_ready_candidate_is_accepted() {
    let decision = candidate(&candidate_context());
    assert_eq!(decision.action, CandidateAction::Accept);
    assert_eq!(decision.commit, CandidateCommit::Wait);
    assert_eq!(decision.anchor, Anchor::new(1, 2, 3));
}

#[test]
fn an_accepted_candidate_schedules_its_first_commit() {
    let paused = candidate(&CandidateContext {
        phase: Phase::Paused,
        ..candidate_context()
    });
    assert_eq!(paused.commit, CandidateCommit::NowLive);
    assert_eq!(paused.anchor, Anchor::new(1, 2, 3));
    let system = candidate(&CandidateContext {
        engine: VoiceEngine::SystemReadyIdle,
        active_line: Some(Anchor::new(4, 5, 6)),
        ..candidate_context()
    });
    assert_eq!(system.commit, CandidateCommit::NowLine);
    assert_eq!(system.anchor, Anchor::new(4, 5, 6));
    let speaking = candidate(&CandidateContext {
        engine: VoiceEngine::SystemReadySpeaking,
        active_line: Some(Anchor::new(0, 0, 0)),
        ..candidate_context()
    });
    assert_eq!(speaking.commit, CandidateCommit::DeferTts);
    let waiting = candidate(&CandidateContext {
        engine: VoiceEngine::SystemInitializing,
        ..candidate_context()
    });
    assert_eq!(waiting.commit, CandidateCommit::Wait);
}

#[test]
fn malformed_requests_never_change_the_voice() {
    for request in [
        "{",
        &serde_json::json!({ "event": "switch", "phase": "bogus" }).to_string(),
        &serde_json::json!({ "event": "bogus" }).to_string(),
    ] {
        let value: serde_json::Value =
            serde_json::from_str(&super::decide_json(request)).expect("decision is JSON");
        assert!(value.get("error").is_some(), "{value}");
        assert!(value.get("action").is_none(), "{value}");
    }
}

#[test]
fn java_voice_methods_forward_and_hold_no_decision_branch() {
    let java = include_str!("../../android/AudioService.java");
    let body = |signature: &str| {
        let start = java.find(signature).expect("method exists");
        let body = &java[start..];
        let end = body.find("\n    }\n").expect("method body ends");
        &body[..end]
    };
    let command = body("private void commandSwitch(JSONObject command)");
    assert!(command.contains("requestSwitchDecision("), "{command}");
    assert!(!command.contains("nextVoice.equals(voice)"), "{command}");
    assert!(!command.contains("phase == Phase.PLAYING"), "{command}");
    let speed = body("private void commandSpeed(JSONObject command)");
    assert!(speed.contains("requestSpeedDecision("), "{speed}");
    assert!(!speed.contains("voice.equals(targetVoice)"), "{speed}");
    let requested = body("private float requestedSpeed(JSONObject command, float fallback)");
    assert!(requested.contains("requestClampSpeed("), "{requested}");
    assert!(!requested.contains("Math.max("), "{requested}");
    let prepare = body("private void requestSwitch(Anchor anchor)");
    assert!(prepare.contains("requestSwitchPrepare("), "{prepare}");
    assert!(
        !prepare.contains("preparingSeek() || continuationFromSpine"),
        "{prepare}"
    );
    let commit =
        body("private boolean attemptCommitSwitch(SwitchCandidate candidate, Anchor at)");
    assert!(commit.contains("requestSwitchCommit("), "{commit}");
    assert!(!commit.contains("switchRetry < 1"), "{commit}");
    assert!(
        !commit.contains("covers(candidate.chapter, at)"),
        "{commit}"
    );
    let retry = body("private Anchor switchRetryAnchor()");
    assert!(retry.contains("requestSwitchRetryAnchor("), "{retry}");
    assert!(
        !retry.contains("phase != Phase.PAUSED && isSystem()"),
        "{retry}"
    );
    let candidate =
        body("private void onSwitchChapter(long token, Anchor anchor, String targetVoice,");
    assert!(
        candidate.contains("requestCandidateDecision("),
        "{candidate}"
    );
    assert!(!candidate.contains("ttsReady"), "{candidate}");
    assert!(!candidate.contains("ttsSpeaking"), "{candidate}");
    assert!(!candidate.contains("activeLine"), "{candidate}");
    assert!(!candidate.contains("SYSTEM_VOICE"), "{candidate}");
    assert!(!candidate.contains("phase =="), "{candidate}");
    assert!(!candidate.contains("hasCues("), "{candidate}");
    assert!(
        !candidate.contains("continuationFromSpine >= 0"),
        "{candidate}"
    );
    assert!(candidate.contains("optString(\"commit\""), "{candidate}");
    assert!(candidate.contains("now-live"), "{candidate}");
    assert!(candidate.contains("now-line"), "{candidate}");
    assert!(candidate.contains("defer-tts"), "{candidate}");
}
