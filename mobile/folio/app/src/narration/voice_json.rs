//! JSON bridge adapter for voice-switch and playback-speed decisions.

use super::{
    CandidateContext, CandidateCoverage, CandidateDelivery, CandidatePayload, CommitCandidate,
    CommitContext, CueAvailability, DestinationOwner, EVENT_CANDIDATE, EVENT_CLAMP, EVENT_COMMIT,
    EVENT_PREPARE, EVENT_RETRY_ANCHOR, EVENT_SPEED, EVENT_SWITCH, PrepareContext,
    RetryAnchorContext, SpeedContext, SwitchContext, TtsCommitReadiness, VoiceEngine, candidate,
    commit, normalize_speed, prepare, retry_anchor, select_voice, speed,
};
use crate::narration::{Anchor, Phase};

/// Decides one voice request from the Android service's JSON request.
#[must_use]
pub fn decide_json(input: &str) -> String {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(input) else {
        return error_json("invalid voice request");
    };
    let Some(event) = value.get("event").and_then(serde_json::Value::as_str) else {
        return error_json("unknown voice event");
    };
    match event {
        EVENT_SWITCH => switch_json(&value),
        EVENT_SPEED => speed_json(&value),
        EVENT_CLAMP => {
            let speed = normalize_speed(number_field(&value, "speed"), fallback_field(&value));
            serde_json::json!({ "speed": speed }).to_string()
        }
        EVENT_PREPARE => prepare_json(&value),
        EVENT_COMMIT => commit_json(&value),
        EVENT_RETRY_ANCHOR => retry_anchor_json(&value),
        EVENT_CANDIDATE => candidate_json(&value),
        _ => error_json("unknown voice event"),
    }
}

fn switch_json(value: &serde_json::Value) -> String {
    let Some(phase) = phase_field(value) else {
        return error_json("unknown playback phase");
    };
    let decision = select_voice(SwitchContext {
        same_file: flag_field(value, "same_file"),
        phase,
        same_voice: flag_field(value, "same_voice"),
        same_server: flag_field(value, "same_server"),
        switch_wanted: flag_field(value, "switch_wanted"),
        switch_error: flag_field(value, "switch_error"),
        speed: number_field(value, "speed"),
        fallback: fallback_field(value),
    });
    serde_json::json!({
        "action": decision.action.as_str(),
        "speed": decision.speed,
        "changed": decision.changed,
    })
    .to_string()
}

fn speed_json(value: &serde_json::Value) -> String {
    let decision = speed(SpeedContext {
        file_matches: flag_field(value, "file_matches"),
        voice_matches: flag_field(value, "voice_matches"),
        switch_wanted: flag_field(value, "switch_wanted"),
        switch_target_matches: flag_field(value, "switch_target_matches"),
        speed: number_field(value, "speed"),
        current: fallback_field(value),
        switch_speed: usize_field(value, "switch_speed") as u32,
    });
    serde_json::json!({
        "accepted": decision.accepted,
        "apply": decision.apply,
        "speed": decision.speed,
        "update_switch": decision.update_switch,
        "switch_speed": decision.switch_speed,
    })
    .to_string()
}

fn prepare_json(value: &serde_json::Value) -> String {
    let start = prepare(PrepareContext {
        preparing_seek: flag_field(value, "preparing_seek"),
        continuation: flag_field(value, "continuation"),
    });
    serde_json::json!({ "start": start }).to_string()
}

fn commit_json(value: &serde_json::Value) -> String {
    let candidate = if flag_field(value, "candidate")
        && flag_field(value, "token_matches")
        && flag_field(value, "anchor")
    {
        CommitCandidate::Ready
    } else {
        CommitCandidate::Invalid
    };
    let destination = if flag_field(value, "continuation") {
        DestinationOwner::Continuation
    } else if flag_field(value, "next_chapter_after_sleep") {
        DestinationOwner::NextChapterAfterSleep
    } else if flag_field(value, "sleep_chapter_end_elsewhere") {
        DestinationOwner::SleepChapterEndElsewhere
    } else {
        DestinationOwner::Switch
    };
    let coverage = if flag_field(value, "covers") {
        CandidateCoverage::Covered
    } else if flag_field(value, "chapter") {
        CandidateCoverage::UncoveredInChapter {
            retries_spent: usize_field(value, "switch_retry") as u32,
        }
    } else {
        CandidateCoverage::UncoveredWithoutChapter
    };
    let readiness = if flag_field(value, "defer_tts") {
        TtsCommitReadiness::DeferTts
    } else {
        TtsCommitReadiness::Ready
    };
    let decision = commit(CommitContext {
        candidate,
        destination,
        coverage,
        readiness,
    });
    serde_json::json!({ "action": decision.as_str() }).to_string()
}

fn retry_anchor_json(value: &serde_json::Value) -> String {
    let Some(phase) = phase_field(value) else {
        return error_json("unknown playback phase");
    };
    let anchor = retry_anchor(RetryAnchorContext {
        phase,
        system_voice: flag_field(value, "system_voice"),
        next_speech: flag_field(value, "next_speech"),
        next: Anchor::new(
            usize_field(value, "next_spine"),
            usize_field(value, "next_block"),
            usize_field(value, "next_offset"),
        ),
        live: Anchor::new(
            usize_field(value, "live_spine"),
            usize_field(value, "live_block"),
            usize_field(value, "live_offset"),
        ),
    });
    serde_json::json!({
        "spine": anchor.spine,
        "block": anchor.block,
        "offset": anchor.offset,
    })
    .to_string()
}

fn candidate_json(value: &serde_json::Value) -> String {
    let Some(phase) = phase_field(value) else {
        return error_json("unknown playback phase");
    };
    let string_field = |name: &str| {
        value
            .get(name)
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    };
    let delivery = if !flag_field(value, "token_matches") {
        CandidateDelivery::StaleToken
    } else if flag_field(value, "continuation") {
        CandidateDelivery::SupersededByContinuation
    } else {
        CandidateDelivery::Live
    };
    let payload = if let Some(failure) = string_field("failure") {
        CandidatePayload::Failed(failure)
    } else if !flag_field(value, "parsed") {
        CandidatePayload::Unparsed
    } else {
        let cues = if flag_field(value, "has_cues") {
            CueAvailability::Present
        } else {
            CueAvailability::Empty {
                error: string_field("empty_error").unwrap_or_default(),
            }
        };
        CandidatePayload::Parsed { cues }
    };
    let engine = if !flag_field(value, "system_voice") {
        VoiceEngine::Pack
    } else if flag_field(value, "tts_ready") {
        if flag_field(value, "tts_speaking") {
            VoiceEngine::SystemReadySpeaking
        } else {
            VoiceEngine::SystemReadyIdle
        }
    } else if flag_field(value, "tts_initializing") {
        VoiceEngine::SystemInitializing
    } else {
        VoiceEngine::SystemUnavailable
    };
    let active_line = flag_field(value, "active_line").then(|| {
        Anchor::new(
            usize_field(value, "chapter_spine"),
            usize_field(value, "active_block"),
            usize_field(value, "active_end"),
        )
    });
    let live_anchor = Anchor::new(
        usize_field(value, "live_spine"),
        usize_field(value, "live_block"),
        usize_field(value, "live_offset"),
    );
    let decision = candidate(&CandidateContext {
        phase,
        delivery,
        payload,
        engine,
        active_line,
        live_anchor,
    });
    let mut response = serde_json::json!({
        "action": decision.action.as_str(),
        "commit": decision.commit.as_str(),
        "anchor_spine": decision.anchor.spine,
        "anchor_block": decision.anchor.block,
        "anchor_offset": decision.anchor.offset,
    });
    if let Some(message) = decision.message {
        response["message"] = serde_json::json!(message);
    }
    response.to_string()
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

fn number_field(value: &serde_json::Value, name: &str) -> f64 {
    value
        .get(name)
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(f64::NAN)
}

fn fallback_field(value: &serde_json::Value) -> u32 {
    usize_field(value, "fallback") as u32
}

fn usize_field(value: &serde_json::Value, name: &str) -> usize {
    value
        .get(name)
        .and_then(serde_json::Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or(0)
}

fn error_json(message: &str) -> String {
    serde_json::json!({ "error": message }).to_string()
}

