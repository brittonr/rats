//! Pure private-output route decisions shared by the narration model and Android shell.
//!
//! `AudioService.java` forwards the route-change fact here through the JNI
//! bridge; the returned decision is the only place that decides whether losing
//! a private output pauses narration.

use super::Phase;

/// Facts about a route change the platform reported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteContext {
    /// A narration session is active.
    pub active: bool,
    /// Published transport phase.
    pub phase: Phase,
}

/// Result of one route decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteDecision {
    /// Pause narration before any later command.
    pub pause: bool,
    /// A focus regain must not resume after the private output was lost.
    pub clear_resume_after_focus: bool,
}

/// Decides how losing a private output affects transport.
///
/// The route is noisy when headphones are unplugged or a Bluetooth output
/// disappears. Playing or loading narration pauses so a delivered part cannot
/// start through the speaker; a session that is already paused or stopped
/// keeps its state, because resuming from focus is never a route decision.
#[must_use]
pub const fn noisy(context: RouteContext) -> RouteDecision {
    RouteDecision {
        pause: context.active && matches!(context.phase, Phase::Playing | Phase::Loading),
        clear_resume_after_focus: context.active,
    }
}

/// Decides a route change from the Android service's JSON request.
///
/// A malformed request returns `{"error":"..."}` and never a pause decision.
#[must_use]
pub fn decide_json(input: &str) -> String {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(input) else {
        return error_json("invalid route request");
    };
    let Some(phase) = value
        .get("phase")
        .and_then(serde_json::Value::as_str)
        .and_then(Phase::parse)
    else {
        return error_json("unknown playback phase");
    };
    let active = value
        .get("active")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let decision = noisy(RouteContext { active, phase });
    serde_json::json!({
        "pause": decision.pause,
        "clear_resume_after_focus": decision.clear_resume_after_focus,
    })
    .to_string()
}

fn error_json(message: &str) -> String {
    serde_json::json!({ "error": message }).to_string()
}

#[cfg(test)]
mod tests {
    use super::{RouteContext, decide_json, noisy};
    use crate::narration::Phase;

    #[test]
    fn playing_narration_pauses_when_the_route_becomes_noisy() {
        let decision = noisy(RouteContext {
            active: true,
            phase: Phase::Playing,
        });
        assert!(decision.pause);
        assert!(decision.clear_resume_after_focus);
    }

    #[test]
    fn paused_or_stopped_or_inactive_sessions_keep_their_state() {
        for context in [
            RouteContext {
                active: true,
                phase: Phase::Paused,
            },
            RouteContext {
                active: true,
                phase: Phase::Stopped,
            },
            RouteContext {
                active: false,
                phase: Phase::Playing,
            },
        ] {
            assert!(!noisy(context).pause, "{context:?}");
        }
        assert!(
            !noisy(RouteContext {
                active: false,
                phase: Phase::Playing,
            })
            .clear_resume_after_focus
        );
    }

    #[test]
    fn a_loading_route_loss_pauses_before_any_part_starts() {
        let decision = noisy(RouteContext {
            active: true,
            phase: Phase::Loading,
        });
        assert!(decision.pause);
        assert!(decision.clear_resume_after_focus);
    }

    #[test]
    fn json_playing_route_change_pauses() {
        let response: serde_json::Value =
            serde_json::from_str(&decide_json(r#"{"active":true,"phase":"playing"}"#))
                .expect("decision is JSON");
        assert_eq!(response["pause"], true);
        assert_eq!(response["clear_resume_after_focus"], true);
    }

    #[test]
    fn json_loading_route_change_pauses() {
        let response: serde_json::Value =
            serde_json::from_str(&decide_json(r#"{"active":true,"phase":"loading"}"#))
                .expect("decision is JSON");
        assert_eq!(response["pause"], true);
    }

    #[test]
    fn malformed_json_never_pauses() {
        for request in ["{", r#"{"active":true,"phase":"bogus"}"#] {
            let response: serde_json::Value =
                serde_json::from_str(&decide_json(request)).expect("decision is JSON");
            assert!(response.get("error").is_some(), "{response}");
            assert!(response.get("pause").is_none(), "{response}");
        }
    }

    #[test]
    fn java_route_change_forwards_to_the_rust_decision() {
        let java = include_str!("../../android/AudioService.java");
        let receiver = java
            .find("private final BroadcastReceiver noisyOutput")
            .expect("noisyOutput exists");
        let receiver = &java[receiver..];
        let receiver_end = receiver.find("\n    };\n").expect("noisyOutput body ends");
        let receiver = &receiver[..receiver_end];
        assert!(receiver.contains("handleRouteChange()"), "{receiver}");
        assert!(!receiver.contains("pauseInternal"), "{receiver}");
        let start = java
            .find("private void handleRouteChange()")
            .expect("handleRouteChange exists");
        let body = &java[start..];
        let end = body.find("\n    }\n").expect("handleRouteChange body ends");
        let body = &body[..end];
        assert!(body.contains("nativeRouteDecision"), "{body}");
        assert!(body.contains("decision.optBoolean(\"pause\""), "{body}");
        assert!(
            body.contains("decision.optBoolean(\"clear_resume_after_focus\""),
            "{body}"
        );
    }
}
