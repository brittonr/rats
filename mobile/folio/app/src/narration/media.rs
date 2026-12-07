//! Pure buffering and media-button decisions shared with the Android shell.
//!
//! The Android session callback forwards a media toggle while a chapter is
//! loading; the player-delivery paths forward whether playback should start
//! when a prepared part or seek completes. `AudioService.java` executes the
//! returned boolean and holds no buffering decision of its own.

use super::Phase;

/// A media toggle while the service may be buffering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MediaContext {
    /// Published transport phase.
    pub phase: Phase,
}

/// Result of one media toggle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MediaDecision {
    /// Whether the service consumes the key event instead of delegating it.
    pub handled: bool,
    /// Pause the current buffering session.
    pub pause: bool,
}

/// Decides a media play/pause toggle.
///
/// Android toggles BUFFERING to Play, but playback is already requested; while
/// loading the toggle is a Pause. Other phases keep the media-session default
/// because the platform already routes them to the play/pause callbacks.
#[must_use]
pub const fn toggle(context: MediaContext) -> MediaDecision {
    match context.phase {
        Phase::Loading => MediaDecision {
            handled: true,
            pause: true,
        },
        Phase::Stopped | Phase::Playing | Phase::Paused => MediaDecision {
            handled: false,
            pause: false,
        },
    }
}

/// State needed to decide whether a delivered player part starts playback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferContext {
    /// Published transport phase.
    pub phase: Phase,
    /// Playback was requested for this load.
    pub play_requested: bool,
    /// A seek is still in flight.
    pub awaiting_seek: bool,
}

/// Result of one delivery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferDecision {
    /// Start the prepared player now.
    pub start: bool,
}

/// Decides whether a prepared part or completed seek starts playback.
#[must_use]
pub const fn delivery(context: BufferContext) -> BufferDecision {
    BufferDecision {
        start: context.play_requested
            && !matches!(context.phase, Phase::Paused)
            && !context.awaiting_seek,
    }
}

/// Decides a media toggle from the Android service's JSON request.
///
/// A malformed request returns `{"error":"..."}` and delegates the key.
#[must_use]
pub fn media_json(input: &str) -> String {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(input) else {
        return error_json("invalid media request");
    };
    let Some(phase) = value
        .get("phase")
        .and_then(serde_json::Value::as_str)
        .and_then(Phase::parse)
    else {
        return error_json("unknown playback phase");
    };
    let decision = toggle(MediaContext { phase });
    serde_json::json!({
        "handled": decision.handled,
        "pause": decision.pause,
    })
    .to_string()
}

/// Decides a player delivery from the Android service's JSON request.
///
/// A malformed request returns `{"error":"..."}` and never starts playback.
#[must_use]
pub fn buffer_json(input: &str) -> String {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(input) else {
        return error_json("invalid buffer request");
    };
    let Some(phase) = value
        .get("phase")
        .and_then(serde_json::Value::as_str)
        .and_then(Phase::parse)
    else {
        return error_json("unknown playback phase");
    };
    let flag = |name: &str| {
        value
            .get(name)
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false)
    };
    let decision = delivery(BufferContext {
        phase,
        play_requested: flag("play_requested"),
        awaiting_seek: flag("awaiting_seek"),
    });
    serde_json::json!({ "start": decision.start }).to_string()
}

fn error_json(message: &str) -> String {
    serde_json::json!({ "error": message }).to_string()
}

#[cfg(test)]
mod tests {
    use super::{BufferContext, MediaContext, buffer_json, delivery, media_json, toggle};
    use crate::narration::Phase;

    #[test]
    fn loading_toggle_pauses_instead_of_starting_playback() {
        let decision = toggle(MediaContext {
            phase: Phase::Loading,
        });
        assert!(decision.handled);
        assert!(decision.pause);
    }

    #[test]
    fn other_phases_delegate_to_the_media_session() {
        for phase in [Phase::Stopped, Phase::Playing, Phase::Paused] {
            let decision = toggle(MediaContext { phase });
            assert!(!decision.handled, "{phase:?}");
            assert!(!decision.pause, "{phase:?}");
        }
    }

    #[test]
    fn delivery_starts_only_when_requested_and_not_paused_or_seeking() {
        let playing = BufferContext {
            phase: Phase::Playing,
            play_requested: true,
            awaiting_seek: false,
        };
        assert!(delivery(playing).start);
        assert!(
            !delivery(BufferContext {
                phase: Phase::Paused,
                ..playing
            })
            .start
        );
        assert!(
            !delivery(BufferContext {
                awaiting_seek: true,
                ..playing
            })
            .start
        );
        assert!(
            !delivery(BufferContext {
                play_requested: false,
                ..playing
            })
            .start
        );
    }

    #[test]
    fn loading_delivery_starts_when_a_play_was_requested() {
        let decision = delivery(BufferContext {
            phase: Phase::Loading,
            play_requested: true,
            awaiting_seek: false,
        });
        assert!(decision.start);
    }

    #[test]
    fn json_media_and_buffer_decisions_round_trip() {
        let media: serde_json::Value = serde_json::from_str(&media_json(
            &serde_json::json!({ "phase": "loading" }).to_string(),
        ))
        .expect("media decision is JSON");
        assert_eq!(media["handled"], true);
        assert_eq!(media["pause"], true);

        let buffer: serde_json::Value = serde_json::from_str(&buffer_json(
            &serde_json::json!({
                "phase": "playing",
                "play_requested": true,
                "awaiting_seek": false,
            })
            .to_string(),
        ))
        .expect("buffer decision is JSON");
        assert_eq!(buffer["start"], true);
    }

    #[test]
    fn malformed_requests_do_not_start_playback() {
        for response in [media_json("{"), buffer_json("{\"phase\":\"bogus\"}")] {
            let value: serde_json::Value = serde_json::from_str(&response).expect("JSON");
            assert!(value.get("error").is_some());
            assert!(value.get("start").is_none());
            assert!(value.get("handled").is_none());
        }
    }

    #[test]
    fn java_media_and_buffer_methods_forward_and_hold_no_branch() {
        let java = include_str!("../../android/AudioService.java");
        let body = |signature: &str| {
            let start = java.find(signature).expect("method exists");
            let body = &java[start..];
            let end = body.find("\n    }\n").expect("method body ends");
            &body[..end]
        };
        let media = body("public boolean onMediaButtonEvent(Intent intent)");
        assert!(media.contains("handleMediaToggle()"), "{media}");
        assert!(!media.contains("phase == Phase.LOADING"), "{media}");
        let toggle = body("private boolean handleMediaToggle()");
        assert!(toggle.contains("nativeMediaDecision"), "{toggle}");
        for signature in [
            "private void onPartPrepared(int serial, MediaPlayer prepared)",
            "private void onPartSeekComplete(int serial, MediaPlayer prepared)",
        ] {
            let method = body(signature);
            assert!(method.contains("bufferStartDecision()"), "{method}");
            assert!(
                !method.contains("playRequested && phase != Phase.PAUSED"),
                "{method}"
            );
        }
    }
}
