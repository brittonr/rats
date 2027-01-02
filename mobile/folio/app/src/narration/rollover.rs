//! Pure chapter-rollover and chapter-navigation decisions shared with the shell.
//!
//! `AudioService.java` forwards the confirmed chapter, the requested sentence
//! direction, and the completed segment here through the JNI bridge. The
//! returned decision is the only place that decides whether a segment continues
//! inside its chapter, rolls into the next one, finishes the book, retries an
//! empty part, or moves the confirmed sentence forward or across chapters.

use super::{Anchor, Phase};

/// Wire event for a completed chapter segment.
pub const EVENT_SEGMENT_END: &str = "segment-end";
/// Wire event for a loaded chapter without playable cues.
pub const EVENT_EMPTY: &str = "empty";
/// Wire event for retrying an empty continuation.
pub const EVENT_RETRY_EMPTY: &str = "retry-empty";
/// Wire event for starting a continuation load.
pub const EVENT_CONTINUATION: &str = "continuation";
/// Wire event for advancing one sentence.
pub const EVENT_ADVANCE: &str = "advance";
/// Wire event for skipping one chapter.
pub const EVENT_SKIP: &str = "skip";
/// Wire event for the continuation anchor of a confirmed chapter.
pub const EVENT_ANCHOR: &str = "anchor";
/// Wire event for the end of one prepared audio part.
pub const EVENT_PART_END: &str = "part-end";

/// Number of empty-part retries before the service reports failure.
pub const MAX_EMPTY_RETRIES: u32 = 20;

/// Facts for one completed segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentContext {
    /// The segment reached the end of its chapter.
    pub complete: bool,
    /// Confirmed chapter spine.
    pub spine: usize,
    /// Chapter count known to the service.
    pub count: usize,
    /// The confirmed chapter has cues.
    pub has_lines: bool,
    /// Block of the last confirmed cue.
    pub last_block: usize,
    /// Byte offset of the end of the last confirmed cue.
    pub last_end: usize,
    /// A prepared voice candidate is waiting to commit.
    pub pending_switch: bool,
}

/// Result of one completed segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentDecision {
    /// Next destination, or `None` at the end of the book.
    pub next: Option<Anchor>,
    /// Anchor a pending voice candidate commits at, if one exists.
    pub switch_anchor: Option<Anchor>,
    /// A pending voice candidate commits before the segment rolls over.
    pub commit_switch: bool,
    /// The book ended.
    pub finish_book: bool,
    /// The segment has no continuation cue and must retry.
    pub retry_empty: bool,
}

/// Decides the next destination for a completed segment.
#[must_use]
pub fn segment_end(context: SegmentContext) -> SegmentDecision {
    let switch_anchor = segment_anchor(context);
    if context.complete {
        let next = context.spine.saturating_add(1);
        if next < context.count {
            return SegmentDecision {
                next: Some(Anchor::new(next, 0, 0)),
                switch_anchor,
                commit_switch: context.pending_switch && switch_anchor.is_some(),
                finish_book: false,
                retry_empty: false,
            };
        }
        return SegmentDecision {
            next: None,
            switch_anchor,
            commit_switch: context.pending_switch && switch_anchor.is_some(),
            finish_book: true,
            retry_empty: false,
        };
    }
    if context.has_lines {
        return SegmentDecision {
            next: Some(Anchor::new(
                context.spine,
                context.last_block,
                context.last_end,
            )),
            switch_anchor,
            commit_switch: context.pending_switch && switch_anchor.is_some(),
            finish_book: false,
            retry_empty: false,
        };
    }
    SegmentDecision {
        next: None,
        switch_anchor,
        commit_switch: false,
        finish_book: false,
        retry_empty: true,
    }
}

fn segment_anchor(context: SegmentContext) -> Option<Anchor> {
    if context.complete {
        let next = context.spine.saturating_add(1);
        return (next < context.count).then(|| Anchor::new(next, 0, 0));
    }
    context
        .has_lines
        .then(|| Anchor::new(context.spine, context.last_block, context.last_end))
}

/// Facts for an empty prepared chapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmptyContext {
    /// The prepared segment reached the end of its chapter.
    pub complete: bool,
    /// Prepared chapter spine.
    pub spine: usize,
    /// Chapter count known to the service.
    pub count: usize,
    /// The service is paused.
    pub paused: bool,
    /// The prepared chapter reports an error.
    pub error: bool,
    /// Empty retries already spent.
    pub retries: u32,
}

/// What an empty prepared chapter does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmptyAction {
    /// Report the prepared error.
    Error,
    /// Publish the paused destination.
    Pause,
    /// Load the continuation destination.
    Continue,
    /// Finish the book.
    Finish,
    /// Retry the empty part after a delay.
    Retry,
    /// Report that the prepared audio is not available.
    Fail,
}

impl EmptyAction {
    /// Stable wire spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Pause => "pause",
            Self::Continue => "continue",
            Self::Finish => "finish",
            Self::Retry => "retry",
            Self::Fail => "fail",
        }
    }
}

/// Result of an empty prepared chapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmptyDecision {
    /// Action the service executes.
    pub action: EmptyAction,
    /// Continuation destination for [`EmptyAction::Continue`].
    pub next: Option<Anchor>,
}

/// Decides an empty prepared chapter.
#[must_use]
pub fn empty(context: EmptyContext) -> EmptyDecision {
    if context.error {
        return EmptyDecision {
            action: EmptyAction::Error,
            next: None,
        };
    }
    if context.paused {
        return EmptyDecision {
            action: EmptyAction::Pause,
            next: None,
        };
    }
    if context.complete {
        let next = context.spine.saturating_add(1);
        if next < context.count {
            return EmptyDecision {
                action: EmptyAction::Continue,
                next: Some(Anchor::new(next, 0, 0)),
            };
        }
        return EmptyDecision {
            action: EmptyAction::Finish,
            next: None,
        };
    }
    if context.retries >= MAX_EMPTY_RETRIES {
        return EmptyDecision {
            action: EmptyAction::Fail,
            next: None,
        };
    }
    EmptyDecision {
        action: EmptyAction::Retry,
        next: None,
    }
}

/// Facts for retrying an empty continuation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetryEmptyContext {
    /// The prepared chapter reports an error.
    pub error: bool,
    /// Empty retries already spent.
    pub retries: u32,
}

/// What an empty continuation retry does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetryEmptyAction {
    /// Report the prepared error.
    Error,
    /// Retry the empty part after a delay.
    Retry,
    /// Report that the prepared audio is not available.
    Fail,
}

impl RetryEmptyAction {
    /// Stable wire spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Retry => "retry",
            Self::Fail => "fail",
        }
    }
}

/// Decides an empty continuation retry.
#[must_use]
pub fn retry_empty(context: RetryEmptyContext) -> RetryEmptyAction {
    if context.error {
        RetryEmptyAction::Error
    } else if context.retries >= MAX_EMPTY_RETRIES {
        RetryEmptyAction::Fail
    } else {
        RetryEmptyAction::Retry
    }
}

/// Decides whether a continuation load publishes the loading phase.
#[must_use]
pub const fn continuation(paused: bool) -> bool {
    !paused
}

/// Facts for advancing one sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdvanceContext {
    /// A chapter is loaded.
    pub chapter: bool,
    /// A confirmed active line exists.
    pub active_line: bool,
    /// Published phase.
    pub phase: Phase,
    /// The active line is the last confirmed cue.
    pub at_last_line: bool,
    /// The chapter reached its end.
    pub complete: bool,
    /// Confirmed chapter spine.
    pub spine: usize,
    /// Chapter count known to the service.
    pub count: usize,
    /// Block of the active line.
    pub block: usize,
    /// Byte offset of the end of the active line.
    pub end: usize,
}

/// Result of advancing one sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdvanceDecision {
    /// Whether another sentence exists.
    pub accepted: bool,
    /// Destination anchor.
    pub target: Anchor,
}

/// Decides the next sentence destination.
#[must_use]
pub fn advance(context: AdvanceContext) -> AdvanceDecision {
    let can_restart = context.chapter
        && context.active_line
        && matches!(context.phase, Phase::Playing | Phase::Paused);
    let accepted = can_restart
        && (!context.at_last_line
            || !context.complete
            || context.spine.saturating_add(1) < context.count);
    if !accepted {
        return AdvanceDecision {
            accepted: false,
            target: Anchor::new(0, 0, 0),
        };
    }
    if context.complete && context.at_last_line {
        AdvanceDecision {
            accepted: true,
            target: Anchor::new(context.spine.saturating_add(1), 0, 0),
        }
    } else {
        AdvanceDecision {
            accepted: true,
            target: Anchor::new(context.spine, context.block, context.end),
        }
    }
}

/// Facts for skipping one chapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkipContext {
    /// Published phase.
    pub phase: Phase,
    /// Chapter count known to the service.
    pub count: usize,
    /// Confirmed chapter spine, or `-1`.
    pub confirmed_spine: i64,
    /// Continuation spine, or `-1`.
    pub continuation_spine: i64,
    /// True for the next chapter.
    pub forward: bool,
}

/// Result of one chapter skip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkipDecision {
    /// Whether the skip is available.
    pub accepted: bool,
    /// Destination spine.
    pub spine: usize,
}

/// Decides one chapter skip.
#[must_use]
pub fn skip(context: SkipContext) -> SkipDecision {
    if !matches!(
        context.phase,
        Phase::Loading | Phase::Playing | Phase::Paused
    ) || context.count == 0
    {
        return SkipDecision {
            accepted: false,
            spine: 0,
        };
    }
    let base = if context.confirmed_spine >= 0 {
        context.confirmed_spine
    } else {
        context.continuation_spine
    };
    if base < 0 {
        return SkipDecision {
            accepted: false,
            spine: 0,
        };
    }
    let target = if context.forward {
        base.saturating_add(1)
    } else {
        base.saturating_sub(1)
    };
    let accepted =
        target >= 0 && usize::try_from(target).is_ok_and(|target| target < context.count);
    SkipDecision {
        accepted,
        spine: usize::try_from(target.max(0)).unwrap_or(0),
    }
}

/// Decides the continuation anchor of a confirmed chapter.
#[must_use]
pub fn continuation_anchor(context: SegmentContext) -> Option<Anchor> {
    segment_anchor(context)
}

/// Facts for the end of one prepared audio part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartEndContext {
    /// Index of the completed part, or `-1`.
    pub part_index: i64,
    /// Number of parts in the confirmed chapter.
    pub part_count: usize,
}

/// Result of one completed audio part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartEndDecision {
    /// Whether another part follows.
    pub play_next: bool,
    /// Index of the next part.
    pub next: usize,
}

/// Decides whether the next prepared part plays or the segment finishes.
#[must_use]
pub fn part_end(context: PartEndContext) -> PartEndDecision {
    let next = usize::try_from(context.part_index)
        .ok()
        .and_then(|index| index.checked_add(1));
    match next {
        Some(next) if next < context.part_count => PartEndDecision {
            play_next: true,
            next,
        },
        _ => PartEndDecision {
            play_next: false,
            next: 0,
        },
    }
}

/// Decides one chapter-navigation request from the Android service's JSON request.
#[must_use]
pub fn decide_json(input: &str) -> String {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(input) else {
        return error_json("invalid rollover request");
    };
    let Some(event) = value.get("event").and_then(serde_json::Value::as_str) else {
        return error_json("unknown rollover event");
    };
    match event {
        EVENT_SEGMENT_END => segment_json(&value),
        EVENT_EMPTY => empty_json(&value),
        EVENT_RETRY_EMPTY => retry_empty_json(&value),
        EVENT_CONTINUATION => {
            let loading = continuation(flag_field(&value, "paused"));
            serde_json::json!({
                "action": if loading { "loading" } else { "paused" },
                "loading": loading,
            })
            .to_string()
        }
        EVENT_ADVANCE => advance_json(&value),
        EVENT_SKIP => skip_json(&value),
        EVENT_ANCHOR => anchor_json(&value),
        EVENT_PART_END => part_end_json(&value),
        _ => error_json("unknown rollover event"),
    }
}

fn segment_json(value: &serde_json::Value) -> String {
    let decision = segment_end(segment_context(value));
    let action = if decision.next.is_some() {
        "continue"
    } else if decision.finish_book {
        "finish"
    } else {
        "empty"
    };
    let mut response = serde_json::json!({
        "action": action,
        "commit_switch": decision.commit_switch,
        "finish_book": decision.finish_book,
        "retry_empty": decision.retry_empty,
    });
    if let Some(next) = decision.next {
        response["spine"] = serde_json::json!(next.spine);
        response["block"] = serde_json::json!(next.block);
        response["offset"] = serde_json::json!(next.offset);
    }
    if let Some(anchor) = decision.switch_anchor {
        response["switch_spine"] = serde_json::json!(anchor.spine);
        response["switch_block"] = serde_json::json!(anchor.block);
        response["switch_offset"] = serde_json::json!(anchor.offset);
    }
    response.to_string()
}

fn empty_json(value: &serde_json::Value) -> String {
    let decision = empty(EmptyContext {
        complete: flag_field(value, "complete"),
        spine: usize_field(value, "spine"),
        count: usize_field(value, "count"),
        paused: flag_field(value, "paused"),
        error: flag_field(value, "error"),
        retries: usize_field(value, "retries") as u32,
    });
    let mut response = serde_json::json!({ "action": decision.action.as_str() });
    if let Some(next) = decision.next {
        response["spine"] = serde_json::json!(next.spine);
        response["block"] = serde_json::json!(next.block);
        response["offset"] = serde_json::json!(next.offset);
    }
    response.to_string()
}

fn retry_empty_json(value: &serde_json::Value) -> String {
    let action = retry_empty(RetryEmptyContext {
        error: flag_field(value, "error"),
        retries: usize_field(value, "retries") as u32,
    });
    serde_json::json!({ "action": action.as_str() }).to_string()
}

fn advance_json(value: &serde_json::Value) -> String {
    let Some(phase) = phase_field(value) else {
        return error_json("unknown playback phase");
    };
    let decision = advance(AdvanceContext {
        chapter: flag_field(value, "chapter"),
        active_line: flag_field(value, "active_line"),
        phase,
        at_last_line: flag_field(value, "at_last_line"),
        complete: flag_field(value, "complete"),
        spine: usize_field(value, "spine"),
        count: usize_field(value, "count"),
        block: usize_field(value, "block"),
        end: usize_field(value, "end"),
    });
    serde_json::json!({
        "accepted": decision.accepted,
        "spine": decision.target.spine,
        "block": decision.target.block,
        "offset": decision.target.offset,
    })
    .to_string()
}

fn skip_json(value: &serde_json::Value) -> String {
    let Some(phase) = phase_field(value) else {
        return error_json("unknown playback phase");
    };
    let decision = skip(SkipContext {
        phase,
        count: usize_field(value, "count"),
        confirmed_spine: i64_field(value, "confirmed_spine"),
        continuation_spine: i64_field(value, "continuation_spine"),
        forward: flag_field(value, "forward"),
    });
    serde_json::json!({
        "accepted": decision.accepted,
        "spine": decision.spine,
    })
    .to_string()
}

fn anchor_json(value: &serde_json::Value) -> String {
    let anchor = continuation_anchor(segment_context(value));
    let mut response = serde_json::json!({ "present": anchor.is_some() });
    if let Some(anchor) = anchor {
        response["spine"] = serde_json::json!(anchor.spine);
        response["block"] = serde_json::json!(anchor.block);
        response["offset"] = serde_json::json!(anchor.offset);
    }
    response.to_string()
}

fn part_end_json(value: &serde_json::Value) -> String {
    let decision = part_end(PartEndContext {
        part_index: i64_field(value, "part_index"),
        part_count: usize_field(value, "part_count"),
    });
    serde_json::json!({
        "action": if decision.play_next { "play_next" } else { "finish" },
        "play_next": decision.play_next,
        "next": decision.next,
    })
    .to_string()
}

fn segment_context(value: &serde_json::Value) -> SegmentContext {
    SegmentContext {
        complete: flag_field(value, "complete"),
        spine: usize_field(value, "spine"),
        count: usize_field(value, "count"),
        has_lines: flag_field(value, "has_lines"),
        last_block: usize_field(value, "last_block"),
        last_end: usize_field(value, "last_end"),
        pending_switch: flag_field(value, "pending_switch"),
    }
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
#[path = "rollover_tests.rs"]
mod tests;
