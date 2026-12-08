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

/// Result of one sleep decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SleepDecision {
    /// Whether the event applies at all.
    pub accepted: bool,
    /// Whether the platform must remove a scheduled expiry.
    pub cancel_pending: bool,
    /// Timer that stays armed after the event.
    pub timer: SleepTimer,
    /// Minutes to schedule before expiry; `0` schedules nothing.
    pub schedule_minutes: u32,
    /// Pause playback now.
    pub pause: bool,
    /// Publish a paused state instead of pausing the player.
    pub emit_paused: bool,
    /// Publish the current phase, for a newly armed timer.
    pub emit_state: bool,
    /// Clear a resume-after-focus request before publishing the pause.
    pub clear_resume_after_focus: bool,
    /// Set when the next chapter is held for the paused session.
    pub next_chapter_after_sleep: Option<usize>,
    /// Clear a previously held chapter.
    pub clear_next_chapter_after_sleep: bool,
    /// Whether the book ended under the chapter-end timer.
    pub finish_book: bool,
    /// Ask for the replacement narrator after holding the paused chapter.
    pub request_switch: bool,
}

impl SleepDecision {
    /// A decision that leaves the service untouched.
    #[must_use]
    pub const fn ignored(timer: SleepTimer) -> Self {
        Self {
            accepted: false,
            cancel_pending: false,
            timer,
            schedule_minutes: 0,
            pause: false,
            emit_paused: false,
            emit_state: false,
            clear_resume_after_focus: false,
            next_chapter_after_sleep: None,
            clear_next_chapter_after_sleep: false,
            finish_book: false,
            request_switch: false,
        }
    }
}

/// Decides one sleep-timer event.
#[must_use]
pub fn decide(context: SleepContext, event: SleepEvent) -> SleepDecision {
    match event {
        SleepEvent::Clear => SleepDecision {
            accepted: true,
            cancel_pending: true,
            timer: SleepTimer::Off,
            ..SleepDecision::ignored(SleepTimer::Off)
        },
        SleepEvent::Set(timer) => {
            if !context.active {
                return SleepDecision::ignored(context.timer);
            }
            SleepDecision {
                accepted: true,
                cancel_pending: true,
                timer,
                schedule_minutes: timer.minutes(),
                emit_state: true,
                ..SleepDecision::ignored(timer)
            }
        }
        SleepEvent::Expire => {
            let paused = context.phase == Phase::Paused;
            SleepDecision {
                accepted: true,
                cancel_pending: true,
                timer: SleepTimer::Off,
                pause: !paused,
                emit_paused: paused,
                clear_resume_after_focus: paused,
                ..SleepDecision::ignored(SleepTimer::Off)
            }
        }
        SleepEvent::ChapterEnd {
            spine,
            count,
            complete,
        } => {
            if context.timer != SleepTimer::ChapterEnd || !complete {
                return SleepDecision::ignored(context.timer);
            }
            let has_next = spine.saturating_add(1) < count;
            let paused = context.phase == Phase::Paused;
            let next_spine = spine.saturating_add(1);
            let pending_matches =
                context.pending_switch_spine == i64::try_from(next_spine).unwrap_or(-1);
            SleepDecision {
                accepted: true,
                cancel_pending: true,
                timer: SleepTimer::Off,
                pause: has_next && !paused,
                emit_paused: has_next && paused,
                clear_resume_after_focus: has_next && paused,
                next_chapter_after_sleep: has_next.then_some(next_spine),
                clear_next_chapter_after_sleep: !has_next,
                finish_book: !has_next,
                request_switch: has_next && context.switch_wanted && !pending_matches,
                ..SleepDecision::ignored(SleepTimer::Off)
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
    let mut response = serde_json::json!({
        "accepted": decision.accepted,
        "cancel_pending": decision.cancel_pending,
        "timer": bridge_timer_wire(decision.timer),
        "schedule_minutes": decision.schedule_minutes,
        "pause": decision.pause,
        "emit_paused": decision.emit_paused,
        "emit_state": decision.emit_state,
        "clear_resume_after_focus": decision.clear_resume_after_focus,
        "finish_book": decision.finish_book,
        "request_switch": decision.request_switch,
    });
    if let Some(next) = decision.next_chapter_after_sleep {
        response["next_chapter_after_sleep"] = serde_json::json!(next);
    }
    if decision.clear_next_chapter_after_sleep {
        response["next_chapter_after_sleep"] = serde_json::json!(-1);
    }
    response.to_string()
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
        EVENT_CHAPTER_END, EVENT_CLEAR, EVENT_EXPIRE, EVENT_SET, SleepContext, SleepEvent, decide,
        decide_json,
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
        assert!(decision.accepted);
        assert!(decision.cancel_pending);
        assert_eq!(decision.timer, SleepTimer::Min30);
        assert_eq!(decision.schedule_minutes, 30);
        assert!(decision.emit_state);
        assert!(!decision.pause);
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
        assert!(!decision.accepted);
        assert_eq!(decision.timer, SleepTimer::Off);
        assert_eq!(decision.schedule_minutes, 0);
    }

    #[test]
    fn expiry_pauses_playing_and_clears_the_timer() {
        let decision = decide(
            context(Phase::Playing, SleepTimer::Min15),
            SleepEvent::Expire,
        );
        assert!(decision.accepted);
        assert_eq!(decision.timer, SleepTimer::Off);
        assert!(decision.pause);
        assert!(!decision.emit_paused);
    }

    #[test]
    fn expiry_while_paused_clears_resume_and_publishes_paused() {
        let decision = decide(
            context(Phase::Paused, SleepTimer::Min15),
            SleepEvent::Expire,
        );
        assert!(!decision.pause);
        assert!(decision.emit_paused);
        assert!(decision.clear_resume_after_focus);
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
        assert!(decision.accepted);
        assert_eq!(decision.next_chapter_after_sleep, Some(2));
        assert!(decision.pause);
        assert!(decision.cancel_pending);
        assert_eq!(decision.timer, SleepTimer::Off);
        assert!(!decision.finish_book);
        assert!(!decision.request_switch);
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
        assert!(wanted.request_switch);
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
        assert!(!matching.request_switch);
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
        assert!(!finished.request_switch);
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
        assert!(decision.emit_paused);
        assert!(decision.clear_resume_after_focus);
        assert_eq!(decision.next_chapter_after_sleep, Some(1));
        assert!(!decision.pause);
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
        assert!(decision.finish_book);
        assert!(decision.clear_next_chapter_after_sleep);
        assert_eq!(decision.next_chapter_after_sleep, None);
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
        assert!(!decision.accepted);
        assert!(!decision.pause);
        assert_eq!(decision.timer, SleepTimer::Min15);
    }

    #[test]
    fn clear_cancels_without_pausing() {
        let decision = decide(
            context(Phase::Playing, SleepTimer::Min15),
            SleepEvent::Clear,
        );
        assert!(decision.accepted);
        assert!(decision.cancel_pending);
        assert_eq!(decision.timer, SleepTimer::Off);
        assert!(!decision.pause);
        assert!(!decision.emit_state);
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
