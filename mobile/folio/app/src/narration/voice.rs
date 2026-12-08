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

/// Facts for committing a prepared switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommitContext {
    /// A candidate exists.
    pub candidate: bool,
    /// The candidate token matches the live switch.
    pub token_matches: bool,
    /// A confirmed anchor exists.
    pub anchor: bool,
    /// A continuation owns the destination.
    pub continuation: bool,
    /// The chapter-end sleep timer owns the destination.
    pub next_chapter_after_sleep: bool,
    /// The chapter-end sleep timer stops at a different spine.
    pub sleep_chapter_end_elsewhere: bool,
    /// The candidate covers the commit anchor.
    pub covers: bool,
    /// A chapter is loaded.
    pub chapter: bool,
    /// Number of retries already spent.
    pub switch_retry: u32,
    /// A system-voice candidate waits for text-to-speech to become ready.
    pub defer_tts: bool,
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
    if !context.candidate || !context.token_matches || !context.anchor {
        return CommitAction::Drop;
    }
    if context.continuation
        || context.next_chapter_after_sleep
        || context.sleep_chapter_end_elsewhere
    {
        return CommitAction::Hold;
    }
    if !context.covers {
        if !context.chapter {
            return CommitAction::Drop;
        }
        return if context.switch_retry < 1 {
            CommitAction::Retry
        } else {
            CommitAction::Fail
        };
    }
    if context.defer_tts {
        return CommitAction::Defer;
    }
    CommitAction::Commit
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

/// Facts about a prepared voice candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateContext {
    /// Published phase.
    pub phase: Phase,
    /// The candidate token matches the live switch.
    pub token_matches: bool,
    /// A continuation owns the destination.
    pub continuation: bool,
    /// Raw preparation failure, if any.
    pub failure: Option<String>,
    /// The chapter payload parsed.
    pub parsed: bool,
    /// The target is the platform speech engine.
    pub system_voice: bool,
    /// Text-to-speech is ready.
    pub tts_ready: bool,
    /// Text-to-speech is initializing.
    pub tts_initializing: bool,
    /// The candidate has prepared cues.
    pub has_cues: bool,
    /// Error reported by the parsed chapter.
    pub empty_error: String,
    /// Text-to-speech is currently speaking.
    pub tts_speaking: bool,
    /// A confirmed active line exists.
    pub active_line: bool,
    /// Confirmed chapter spine.
    pub chapter_spine: usize,
    /// Block of the active line.
    pub active_block: usize,
    /// Byte offset of the end of the active line.
    pub active_end: usize,
    /// Confirmed live anchor spine.
    pub live_spine: usize,
    /// Confirmed live anchor block.
    pub live_block: usize,
    /// Confirmed live anchor byte offset.
    pub live_offset: usize,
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
    if !context.token_matches || context.phase == Phase::Stopped {
        return wait(CandidateAction::Drop, None);
    }
    if context.continuation {
        return wait(CandidateAction::Drop, None);
    }
    if let Some(failure) = &context.failure {
        return wait(CandidateAction::Fail, Some(failure.clone()));
    }
    if !context.parsed {
        return wait(
            CandidateAction::Fail,
            Some("cannot read the new voice".to_owned()),
        );
    }
    if context.system_voice && !context.tts_ready && !context.tts_initializing {
        return wait(
            CandidateAction::Fail,
            Some("no downloaded English voice is installed".to_owned()),
        );
    }
    if !context.has_cues {
        let message = if context.empty_error.is_empty() {
            "the new voice has no prepared audio".to_owned()
        } else {
            context.empty_error.clone()
        };
        return wait(CandidateAction::Fail, Some(message));
    }
    let live = super::Anchor::new(context.live_spine, context.live_block, context.live_offset);
    let (commit, anchor) = if matches!(context.phase, Phase::Paused | Phase::Loading) {
        (CandidateCommit::NowLive, live)
    } else if context.system_voice && context.tts_ready {
        if !context.tts_speaking && context.active_line {
            (
                CandidateCommit::NowLine,
                super::Anchor::new(
                    context.chapter_spine,
                    context.active_block,
                    context.active_end,
                ),
            )
        } else {
            (CandidateCommit::DeferTts, live)
        }
    } else {
        (CandidateCommit::Wait, live)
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
    let decision = commit(CommitContext {
        candidate: flag_field(value, "candidate"),
        token_matches: flag_field(value, "token_matches"),
        anchor: flag_field(value, "anchor"),
        continuation: flag_field(value, "continuation"),
        next_chapter_after_sleep: flag_field(value, "next_chapter_after_sleep"),
        sleep_chapter_end_elsewhere: flag_field(value, "sleep_chapter_end_elsewhere"),
        covers: flag_field(value, "covers"),
        chapter: flag_field(value, "chapter"),
        switch_retry: usize_field(value, "switch_retry") as u32,
        defer_tts: flag_field(value, "defer_tts"),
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
        next: super::Anchor::new(
            usize_field(value, "next_spine"),
            usize_field(value, "next_block"),
            usize_field(value, "next_offset"),
        ),
        live: super::Anchor::new(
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
    let decision = candidate(&CandidateContext {
        phase,
        token_matches: flag_field(value, "token_matches"),
        continuation: flag_field(value, "continuation"),
        failure: string_field("failure"),
        parsed: flag_field(value, "parsed"),
        system_voice: flag_field(value, "system_voice"),
        tts_ready: flag_field(value, "tts_ready"),
        tts_initializing: flag_field(value, "tts_initializing"),
        has_cues: flag_field(value, "has_cues"),
        empty_error: string_field("empty_error").unwrap_or_default(),
        tts_speaking: flag_field(value, "tts_speaking"),
        active_line: flag_field(value, "active_line"),
        chapter_spine: usize_field(value, "chapter_spine"),
        active_block: usize_field(value, "active_block"),
        active_end: usize_field(value, "active_end"),
        live_spine: usize_field(value, "live_spine"),
        live_block: usize_field(value, "live_block"),
        live_offset: usize_field(value, "live_offset"),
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

#[cfg(test)]
mod tests {
    use super::{
        CandidateAction, CandidateCommit, CandidateContext, CommitAction, CommitContext,
        EVENT_CANDIDATE, EVENT_CLAMP, EVENT_COMMIT, EVENT_PREPARE, EVENT_RETRY_ANCHOR, EVENT_SPEED,
        EVENT_SWITCH, PrepareContext, RetryAnchorContext, SpeedContext, SwitchAction,
        SwitchContext, candidate, commit, normalize_speed, prepare, retry_anchor, select_voice,
        speed,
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
            candidate: true,
            token_matches: true,
            anchor: true,
            continuation: false,
            next_chapter_after_sleep: false,
            sleep_chapter_end_elsewhere: false,
            covers: true,
            chapter: true,
            switch_retry: 0,
            defer_tts: false,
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
                token_matches: false,
                ..commit_context()
            }),
            CommitAction::Drop
        );
        assert_eq!(
            commit(CommitContext {
                continuation: true,
                ..commit_context()
            }),
            CommitAction::Hold
        );
        assert_eq!(
            commit(CommitContext {
                next_chapter_after_sleep: true,
                ..commit_context()
            }),
            CommitAction::Hold
        );
        assert_eq!(
            commit(CommitContext {
                sleep_chapter_end_elsewhere: true,
                ..commit_context()
            }),
            CommitAction::Hold
        );
    }

    #[test]
    fn an_uncovered_candidate_retries_once_then_fails() {
        assert_eq!(
            commit(CommitContext {
                covers: false,
                ..commit_context()
            }),
            CommitAction::Retry
        );
        assert_eq!(
            commit(CommitContext {
                covers: false,
                switch_retry: 1,
                ..commit_context()
            }),
            CommitAction::Fail
        );
        assert_eq!(
            commit(CommitContext {
                covers: false,
                chapter: false,
                ..commit_context()
            }),
            CommitAction::Drop
        );
    }

    #[test]
    fn a_system_voice_candidate_waits_for_tts() {
        assert_eq!(
            commit(CommitContext {
                defer_tts: true,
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
            token_matches: true,
            continuation: false,
            failure: None,
            parsed: true,
            system_voice: false,
            tts_ready: false,
            tts_initializing: false,
            has_cues: true,
            empty_error: String::new(),
            tts_speaking: false,
            active_line: false,
            chapter_spine: 0,
            active_block: 0,
            active_end: 0,
            live_spine: 1,
            live_block: 2,
            live_offset: 3,
        }
    }

    #[test]
    fn a_stale_or_continuation_candidate_is_dropped() {
        assert_eq!(
            candidate(&CandidateContext {
                token_matches: false,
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
                continuation: true,
                ..candidate_context()
            })
            .action,
            CandidateAction::Drop
        );
    }

    #[test]
    fn a_failed_unparsed_or_empty_candidate_reports_the_model_message() {
        let failed = candidate(&CandidateContext {
            failure: Some("network down".to_owned()),
            ..candidate_context()
        });
        assert_eq!(failed.action, CandidateAction::Fail);
        assert_eq!(failed.message.as_deref(), Some("network down"));
        let unparsed = candidate(&CandidateContext {
            parsed: false,
            has_cues: false,
            ..candidate_context()
        });
        assert_eq!(
            unparsed.message.as_deref(),
            Some("cannot read the new voice")
        );
        let empty = candidate(&CandidateContext {
            has_cues: false,
            empty_error: "the pack is stale".to_owned(),
            ..candidate_context()
        });
        assert_eq!(empty.message.as_deref(), Some("the pack is stale"));
        let no_error = candidate(&CandidateContext {
            has_cues: false,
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
                system_voice: true,
                ..candidate_context()
            })
            .message
            .as_deref(),
            Some("no downloaded English voice is installed")
        );
        assert_eq!(
            candidate(&CandidateContext {
                system_voice: true,
                tts_initializing: true,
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
            system_voice: true,
            tts_ready: true,
            active_line: true,
            chapter_spine: 4,
            active_block: 5,
            active_end: 6,
            ..candidate_context()
        });
        assert_eq!(system.commit, CandidateCommit::NowLine);
        assert_eq!(system.anchor, Anchor::new(4, 5, 6));
        let speaking = candidate(&CandidateContext {
            system_voice: true,
            tts_ready: true,
            tts_speaking: true,
            active_line: true,
            ..candidate_context()
        });
        assert_eq!(speaking.commit, CandidateCommit::DeferTts);
        let waiting = candidate(&CandidateContext {
            system_voice: true,
            tts_ready: false,
            tts_initializing: true,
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
}
