//! Pure sleep-timer decisions shared by the narration model and Android shell.
//!
//! `AudioService.java` forwards the timer selection, phase, and completed
//! chapter through the JNI bridge. The returned decision is the only place
//! that decides whether to arm, cancel, pause, hold the next chapter, or
//! finish the book.

use super::{Phase, SleepTimer};

/// Wire event that arms a timer.
pub const EVENT_SET: &str = "set";
/// Wire event that cancels a timer.
pub const EVENT_CLEAR: &str = "clear";
/// Wire event that delivers timer expiry.
pub const EVENT_EXPIRE: &str = "expire";
/// Wire event that reports a completed segment.
pub const EVENT_CHAPTER_END: &str = "chapter-end";

/// One sleep-timer input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SleepEvent {
    /// A user selected a timer.
    Set(SleepTimer),
    /// The timer is cancelled without a decision.
    Clear,
    /// The scheduled minute timer expired.
    Expire,
    /// A segment completed.
    ChapterEnd {
        /// Completed spine.
        spine: usize,
        /// Chapter count known to the service.
        count: usize,
        /// Whether the completed segment reached the end of its timeline.
        complete: bool,
    },
}

/// Platform state needed for one sleep decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SleepContext {
    /// Whether a narration session is active.
    pub active: bool,
    /// Published transport phase.
    pub phase: Phase,
    /// Currently armed timer.
    pub timer: SleepTimer,
    /// A replacement narrator was requested.
    pub switch_wanted: bool,
    /// Spine of the pending switch candidate, or `-1`.
    pub pending_switch_spine: i64,
}

/// How an expired or chapter-end sleep timer stops playback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SleepStop {
    /// Pause the active player now.
    PausePlayer,
    /// Playback is already paused: clear focus-resume and publish paused state.
    PublishPaused,
}

impl SleepStop {
    const fn from_phase(phase: Phase) -> Self {
        if matches!(phase, Phase::Paused) {
            Self::PublishPaused
        } else {
            Self::PausePlayer
        }
    }
}

/// Result of one sleep decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SleepDecision {
    /// Event does not apply; leave the armed timer untouched.
    Ignored {
        /// Currently armed timer preserved unchanged.
        timer: SleepTimer,
    },
    /// Timer was cleared without pausing or emitting state.
    Cleared,
    /// Timer was armed (or turned off explicitly on an active session).
    Armed {
        /// Timer that stays armed after the event.
        timer: SleepTimer,
        /// Minutes to schedule before expiry; `0` schedules nothing.
        schedule_minutes: u32,
    },
    /// A scheduled minute timer expired.
    Expired {
        /// How playback stops for the expiry.
        stop: SleepStop,
    },
    /// Chapter-end timer held the next chapter and stopped playback.
    ChapterEndHeld {
        /// Next spine held for the paused session.
        next_chapter: usize,
        /// How playback stops for the hold.
        stop: SleepStop,
        /// Ask for the replacement narrator after holding the paused chapter.
        request_switch: bool,
    },
    /// Chapter-end timer fired on the final chapter and finished the book.
    BookFinished,
}

impl SleepDecision {
    /// A decision that leaves the service untouched.
    #[must_use]
    pub const fn ignored(timer: SleepTimer) -> Self {
        Self::Ignored { timer }
    }

    /// Timer that remains armed after applying this decision.
    #[must_use]
    pub const fn timer(self) -> SleepTimer {
        match self {
            Self::Ignored { timer } | Self::Armed { timer, .. } => timer,
            Self::Cleared
            | Self::Expired { .. }
            | Self::ChapterEndHeld { .. }
            | Self::BookFinished => SleepTimer::Off,
        }
    }
}

/// Decides one sleep-timer event.
#[must_use]
pub fn decide(context: SleepContext, event: SleepEvent) -> SleepDecision {
    match event {
        SleepEvent::Clear => SleepDecision::Cleared,
        SleepEvent::Set(timer) => {
            if !context.active {
                return SleepDecision::ignored(context.timer);
            }
            SleepDecision::Armed {
                timer,
                schedule_minutes: timer.minutes(),
            }
        }
        SleepEvent::Expire => SleepDecision::Expired {
            stop: SleepStop::from_phase(context.phase),
        },
        SleepEvent::ChapterEnd {
            spine,
            count,
            complete,
        } => {
            if context.timer != SleepTimer::ChapterEnd || !complete {
                return SleepDecision::ignored(context.timer);
            }
            let next_spine = spine.saturating_add(1);
            if next_spine >= count {
                return SleepDecision::BookFinished;
            }
            let pending_matches =
                context.pending_switch_spine == i64::try_from(next_spine).unwrap_or(-1);
            SleepDecision::ChapterEndHeld {
                next_chapter: next_spine,
                stop: SleepStop::from_phase(context.phase),
                request_switch: context.switch_wanted && !pending_matches,
            }
        }
    }
}

/// Decides one sleep-timer event from the Android service's JSON request.
///
/// A malformed request returns `{"error":"..."}` and never pauses or arms.
#[must_use]
pub fn decide_json(input: &str) -> String {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(input) else {
        return error_json("invalid sleep request");
    };
    let Some(phase) = value
        .get("phase")
        .and_then(serde_json::Value::as_str)
        .and_then(Phase::parse)
    else {
        return error_json("unknown playback phase");
    };
    let Some(event_name) = value.get("event").and_then(serde_json::Value::as_str) else {
        return error_json("unknown sleep event");
    };
    let timer = match value.get("timer").and_then(serde_json::Value::as_str) {
        Some(timer) => match bridge_timer_from_wire(timer) {
            Some(timer) => timer,
            None => return error_json("unknown sleep timer"),
        },
        None => SleepTimer::Off,
    };
    let usize_field = |name: &str| {
        value
            .get(name)
            .and_then(serde_json::Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .unwrap_or(0)
    };
    let context = SleepContext {
        active: value
            .get("active")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        phase,
        timer,
        switch_wanted: value
            .get("switch_wanted")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        pending_switch_spine: value
            .get("pending_switch_spine")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(-1),
    };
    let event = match event_name {
        EVENT_SET => SleepEvent::Set(timer),
        EVENT_CLEAR => SleepEvent::Clear,
        EVENT_EXPIRE => SleepEvent::Expire,
        EVENT_CHAPTER_END => SleepEvent::ChapterEnd {
            spine: usize_field("spine"),
            count: usize_field("count"),
            complete: value
                .get("complete")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false),
        },
        _ => return error_json("unknown sleep event"),
    };
    let decision = decide(context, event);
    decision_to_json(decision).to_string()
}

fn decision_to_json(decision: SleepDecision) -> serde_json::Value {
    let accepted = !matches!(decision, SleepDecision::Ignored { .. });
    let (schedule_minutes, stop, emit_state, next_chapter, clear_next, finish_book, request_switch) =
        match decision {
            SleepDecision::Ignored { .. } | SleepDecision::Cleared => {
                (0, None, false, None, false, false, false)
            }
            SleepDecision::Armed {
                schedule_minutes, ..
            } => (schedule_minutes, None, true, None, false, false, false),
            SleepDecision::Expired { stop } => (0, Some(stop), false, None, false, false, false),
            SleepDecision::ChapterEndHeld {
                next_chapter,
                stop,
                request_switch,
            } => (
                0,
                Some(stop),
                false,
                Some(next_chapter),
                false,
                false,
                request_switch,
            ),
            SleepDecision::BookFinished => (0, None, false, None, true, true, false),
        };
    let pause = matches!(stop, Some(SleepStop::PausePlayer));
    let emit_paused = matches!(stop, Some(SleepStop::PublishPaused));
    let mut response = serde_json::json!({
        "accepted": accepted,
        "cancel_pending": accepted,
        "timer": bridge_timer_wire(decision.timer()),
        "schedule_minutes": schedule_minutes,
        "pause": pause,
        "emit_paused": emit_paused,
        "emit_state": emit_state,
        "clear_resume_after_focus": emit_paused,
        "finish_book": finish_book,
        "request_switch": request_switch,
    });
    if let Some(next) = next_chapter {
        response["next_chapter_after_sleep"] = serde_json::json!(next);
    }
    if clear_next {
        response["next_chapter_after_sleep"] = serde_json::json!(-1);
    }
    response
}

/// Android and the reader command share this timer wire spelling.
fn bridge_timer_wire(timer: SleepTimer) -> &'static str {
    match timer {
        SleepTimer::Off => "off",
        SleepTimer::Min15 => "min15",
        SleepTimer::Min30 => "min30",
        SleepTimer::ChapterEnd => "chapter_end",
    }
}

fn bridge_timer_from_wire(value: &str) -> Option<SleepTimer> {
    match value {
        "off" => Some(SleepTimer::Off),
        "min15" => Some(SleepTimer::Min15),
        "min30" => Some(SleepTimer::Min30),
        "chapter_end" => Some(SleepTimer::ChapterEnd),
        _ => None,
    }
}

fn error_json(message: &str) -> String {
    serde_json::json!({ "error": message }).to_string()
}

#[cfg(test)]
mod tests {
    use super::{
        EVENT_CHAPTER_END, EVENT_EXPIRE, EVENT_SET, SleepContext, SleepDecision, SleepEvent,
        SleepStop, decide, decide_json,
    };
    use crate::narration::{Phase, SleepTimer};

    fn context(phase: Phase, timer: SleepTimer) -> SleepContext {
        SleepContext {
            active: true,
            phase,
            timer,
            switch_wanted: false,
            pending_switch_spine: -1,
        }
    }

    #[test]
    fn set_arms_and_schedules_a_minute_timer() {
        let decision = decide(
            context(Phase::Playing, SleepTimer::Off),
            SleepEvent::Set(SleepTimer::Min30),
        );
        assert_eq!(
            decision,
            SleepDecision::Armed {
                timer: SleepTimer::Min30,
                schedule_minutes: 30,
            }
        );
    }

    #[test]
    fn set_without_an_active_session_is_ignored() {
        let decision = decide(
            SleepContext {
                active: false,
                ..context(Phase::Stopped, SleepTimer::Off)
            },
            SleepEvent::Set(SleepTimer::Min15),
        );
        assert_eq!(decision, SleepDecision::Ignored { timer: SleepTimer::Off });
    }

    #[test]
    fn expiry_pauses_playing_and_clears_the_timer() {
        let decision = decide(
            context(Phase::Playing, SleepTimer::Min15),
            SleepEvent::Expire,
        );
        assert_eq!(
            decision,
            SleepDecision::Expired {
                stop: SleepStop::PausePlayer,
            }
        );
    }

    #[test]
    fn expiry_while_paused_clears_resume_and_publishes_paused() {
        let decision = decide(
            context(Phase::Paused, SleepTimer::Min15),
            SleepEvent::Expire,
        );
        assert_eq!(
            decision,
            SleepDecision::Expired {
                stop: SleepStop::PublishPaused,
            }
        );
    }

    #[test]
    fn chapter_end_holds_the_next_chapter() {
        let decision = decide(
            context(Phase::Playing, SleepTimer::ChapterEnd),
            SleepEvent::ChapterEnd {
                spine: 1,
                count: 4,
                complete: true,
            },
        );
        assert_eq!(
            decision,
            SleepDecision::ChapterEndHeld {
                next_chapter: 2,
                stop: SleepStop::PausePlayer,
                request_switch: false,
            }
        );
    }

    #[test]
    fn chapter_end_requests_a_switch_only_when_no_pending_candidate_matches() {
        let wanted = decide(
            SleepContext {
                switch_wanted: true,
                ..context(Phase::Paused, SleepTimer::ChapterEnd)
            },
            SleepEvent::ChapterEnd {
                spine: 1,
                count: 4,
                complete: true,
            },
        );
        assert_eq!(
            wanted,
            SleepDecision::ChapterEndHeld {
                next_chapter: 2,
                stop: SleepStop::PublishPaused,
                request_switch: true,
            }
        );
        let matching = decide(
            SleepContext {
                switch_wanted: true,
                pending_switch_spine: 2,
                ..context(Phase::Paused, SleepTimer::ChapterEnd)
            },
            SleepEvent::ChapterEnd {
                spine: 1,
                count: 4,
                complete: true,
            },
        );
        assert_eq!(
            matching,
            SleepDecision::ChapterEndHeld {
                next_chapter: 2,
                stop: SleepStop::PublishPaused,
                request_switch: false,
            }
        );
        let finished = decide(
            SleepContext {
                switch_wanted: true,
                ..context(Phase::Playing, SleepTimer::ChapterEnd)
            },
            SleepEvent::ChapterEnd {
                spine: 2,
                count: 3,
                complete: true,
            },
        );
        assert_eq!(finished, SleepDecision::BookFinished);
    }

    #[test]
    fn chapter_end_while_paused_publishes_the_hold() {
        let decision = decide(
            context(Phase::Paused, SleepTimer::ChapterEnd),
            SleepEvent::ChapterEnd {
                spine: 0,
                count: 2,
                complete: true,
            },
        );
        assert_eq!(
            decision,
            SleepDecision::ChapterEndHeld {
                next_chapter: 1,
                stop: SleepStop::PublishPaused,
                request_switch: false,
            }
        );
    }

    #[test]
    fn chapter_end_at_the_last_chapter_finishes_the_book() {
        let decision = decide(
            context(Phase::Playing, SleepTimer::ChapterEnd),
            SleepEvent::ChapterEnd {
                spine: 2,
                count: 3,
                complete: true,
            },
        );
        assert_eq!(decision, SleepDecision::BookFinished);
    }

    #[test]
    fn chapter_end_without_a_chapter_timer_is_ignored() {
        let decision = decide(
            context(Phase::Playing, SleepTimer::Min15),
            SleepEvent::ChapterEnd {
                spine: 0,
                count: 3,
                complete: true,
            },
        );
        assert_eq!(
            decision,
            SleepDecision::Ignored {
                timer: SleepTimer::Min15,
            }
        );
    }

    #[test]
    fn clear_cancels_without_pausing() {
        let decision = decide(
            context(Phase::Playing, SleepTimer::Min15),
            SleepEvent::Clear,
        );
        assert_eq!(decision, SleepDecision::Cleared);
    }

    #[test]
    fn json_expiry_and_chapter_end_are_decided() {
        let expire = serde_json::json!({
            "event": EVENT_EXPIRE,
            "phase": "playing",
            "active": true,
            "timer": "min15",
        })
        .to_string();
        let response: serde_json::Value =
            serde_json::from_str(&decide_json(&expire)).expect("decision is JSON");
        assert_eq!(response["accepted"], true);
        assert_eq!(response["pause"], true);
        assert_eq!(response["timer"], "off");

        let chapter = serde_json::json!({
            "event": EVENT_CHAPTER_END,
            "phase": "paused",
            "active": true,
            "timer": "chapter_end",
            "spine": 3,
            "count": 5,
            "complete": true,
        })
        .to_string();
        let response: serde_json::Value =
            serde_json::from_str(&decide_json(&chapter)).expect("decision is JSON");
        assert_eq!(response["next_chapter_after_sleep"], 4);
        assert_eq!(response["emit_paused"], true);
        assert_eq!(response["pause"], false);
    }

    #[test]
    fn json_set_requires_an_active_session_and_a_known_timer() {
        let inactive = serde_json::json!({
            "event": EVENT_SET,
            "phase": "stopped",
            "active": false,
            "timer": "min15",
        })
        .to_string();
        let response: serde_json::Value =
            serde_json::from_str(&decide_json(&inactive)).expect("decision is JSON");
        assert_eq!(response["accepted"], false);
        assert_eq!(response["schedule_minutes"], 0);

        let unknown = serde_json::json!({
            "event": EVENT_SET,
            "phase": "playing",
            "active": true,
            "timer": "min90",
        })
        .to_string();
        let response: serde_json::Value =
            serde_json::from_str(&decide_json(&unknown)).expect("decision is JSON");
        assert!(response.get("error").is_some());
        assert!(response.get("pause").is_none());
    }

    #[test]
    fn java_sleep_methods_forward_and_hold_no_decision_branch() {
        let java = include_str!("../../android/AudioService.java");
        let body = |signature: &str| {
            let start = java.find(signature).expect("method exists");
            let body = &java[start..];
            let end = body.find("\n    }\n").expect("method body ends");
            &body[..end]
        };
        let set = body("private void setSleepTimer(SleepTimer timer)");
        assert!(set.contains("requestSleepDecision("), "{set}");
        assert!(!set.contains("timer.minutes > 0"), "{set}");
        let expire = body("private void expireSleepTimer()");
        assert!(expire.contains("requestSleepDecision("), "{expire}");
        assert!(!expire.contains("phase == Phase.PAUSED"), "{expire}");
        let finish = body("private void finishSegment(Chapter loaded)");
        assert!(finish.contains("\"chapter-end\""), "{finish}");
        assert!(!finish.contains("SleepTimer.CHAPTER_END"), "{finish}");
        assert!(finish.contains("optBoolean(\"request_switch\""), "{finish}");
        assert!(!finish.contains("switchWanted"), "{finish}");
        let request =
            body("private JSONObject requestSleepDecision(String event, int spine, int count,");
        assert!(request.contains("switch_wanted"), "{request}");
        assert!(request.contains("pending_switch_spine"), "{request}");
    }
}
