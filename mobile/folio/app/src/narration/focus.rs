//! Pure audio-focus decisions shared by the narration model and Android shell.
//!
//! `AudioService.java` forwards its focus state and change here through the JNI
//! bridge; the returned decision is the only place that decides whether a
//! transient loss pauses and whether a later gain resumes.

use super::Phase;

/// Stable wire spelling for a transient focus loss.
pub const FOCUS_TRANSIENT_LOSS: &str = "transient-loss";
/// Stable wire spelling for a permanent focus loss.
pub const FOCUS_PERMANENT_LOSS: &str = "permanent-loss";
/// Stable wire spelling for focus gain.
pub const FOCUS_GAIN: &str = "gain";

/// One focus change reported by the platform.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusChange {
    /// A transient loss that may resume on gain.
    TransientLoss,
    /// A permanent loss that must not resume.
    PermanentLoss,
    /// Focus was regained.
    Gain,
}

impl FocusChange {
    /// Returns the stable wire spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TransientLoss => FOCUS_TRANSIENT_LOSS,
            Self::PermanentLoss => FOCUS_PERMANENT_LOSS,
            Self::Gain => FOCUS_GAIN,
        }
    }

    /// Parses a stable wire spelling.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            FOCUS_TRANSIENT_LOSS => Some(Self::TransientLoss),
            FOCUS_PERMANENT_LOSS => Some(Self::PermanentLoss),
            FOCUS_GAIN => Some(Self::Gain),
            _ => None,
        }
    }
}

/// Active pause cause affecting audio-focus decisions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseReason {
    /// Not paused by the user, loading, or focus loss.
    None,
    /// A user or sleep-timer pause is in effect.
    User,
    /// A pause arrived while a chapter was loading.
    DuringLoading,
    /// A media toggle paused narration while a chapter was loading.
    MediaDuringLoading,
    /// The current pause came from an earlier focus loss.
    Focus,
}

/// Current audio-focus ownership state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusOwnership {
    /// The process currently holds audio focus.
    Held,
    /// Audio focus was lost; carries whether a subsequent gain may resume.
    Lost {
        /// Whether a focus regain should resume playback.
        resume_on_gain: bool,
    },
    /// Audio focus is neither held nor marked lost.
    Unacquired,
}

impl FocusOwnership {
    const fn is_held(self) -> bool {
        matches!(self, Self::Held)
    }

    const fn resume_on_gain(self) -> bool {
        matches!(
            self,
            Self::Lost {
                resume_on_gain: true
            }
        )
    }
}

/// Focus-relevant transport state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FocusContext {
    /// Published transport phase.
    pub phase: Phase,
    /// Active pause attribution, if any.
    pub pause: PauseReason,
    /// Current audio-focus ownership and resume flag.
    pub focus: FocusOwnership,
}

impl FocusContext {
    /// Creates a focus context with focus held and no active pause.
    #[must_use]
    pub const fn new(phase: Phase) -> Self {
        Self {
            phase,
            pause: PauseReason::None,
            focus: FocusOwnership::Held,
        }
    }
}

/// Result of one focus decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FocusDecision {
    /// Pause the player before applying any later command.
    pub pause: bool,
    /// Resume the player.
    pub resume: bool,
    /// Whether audio focus is held after the change.
    pub focus_held: bool,
    /// Whether a later gain may resume.
    pub resume_after_focus: bool,
    /// Whether the pause is attributed to focus.
    pub paused_by_focus: bool,
}

/// Decides how one focus change affects transport.
#[must_use]
pub fn decide(context: FocusContext, change: FocusChange) -> FocusDecision {
    let mut decision = FocusDecision {
        pause: false,
        resume: false,
        focus_held: context.focus.is_held(),
        resume_after_focus: context.focus.resume_on_gain(),
        paused_by_focus: context.pause == PauseReason::Focus,
    };
    match change {
        FocusChange::TransientLoss | FocusChange::PermanentLoss => {
            let transient = change == FocusChange::TransientLoss;
            decision.focus_held = false;
            let pause = match context.phase {
                Phase::Playing => !matches!(
                    context.pause,
                    PauseReason::User | PauseReason::MediaDuringLoading
                ),
                Phase::Loading => context.pause != PauseReason::User,
                Phase::Stopped | Phase::Paused => false,
            };
            if pause {
                decision.pause = true;
                decision.resume_after_focus = transient;
                if context.phase == Phase::Playing {
                    decision.paused_by_focus = true;
                }
            } else if !transient {
                decision.resume_after_focus = false;
            }
        }
        FocusChange::Gain => {
            decision.focus_held = true;
            decision.resume = context.focus == FocusOwnership::Lost { resume_on_gain: true }
                && context.phase == Phase::Paused
                && !matches!(
                    context.pause,
                    PauseReason::User
                        | PauseReason::DuringLoading
                        | PauseReason::MediaDuringLoading
                );
            decision.resume_after_focus = false;
            if decision.resume {
                decision.paused_by_focus = false;
            }
        }
    }
    decision
}

/// Decides a focus change from the Android service's JSON request.
///
/// A malformed request returns `{"error":"..."}` and never a resume decision.
#[must_use]
pub fn decide_json(input: &str) -> String {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(input) else {
        return error_json("invalid focus request");
    };
    let Some(change) = value
        .get("change")
        .and_then(serde_json::Value::as_str)
        .and_then(FocusChange::parse)
    else {
        return error_json("unknown focus change");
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
    let pause = if flag("user_paused") {
        PauseReason::User
    } else if flag("media_pause_during_loading") {
        PauseReason::MediaDuringLoading
    } else if flag("paused_during_loading") {
        PauseReason::DuringLoading
    } else if flag("paused_by_focus") {
        PauseReason::Focus
    } else {
        PauseReason::None
    };
    let focus = if flag("focus_lost") {
        FocusOwnership::Lost {
            resume_on_gain: flag("resume_after_focus"),
        }
    } else if flag("focus_held") {
        FocusOwnership::Held
    } else {
        FocusOwnership::Unacquired
    };
    let context = FocusContext {
        phase,
        pause,
        focus,
    };
    let decision = decide(context, change);
    serde_json::json!({
        "pause": decision.pause,
        "resume": decision.resume,
        "focus_held": decision.focus_held,
        "resume_after_focus": decision.resume_after_focus,
        "paused_by_focus": decision.paused_by_focus,
    })
    .to_string()
}

fn error_json(message: &str) -> String {
    serde_json::json!({ "error": message }).to_string()
}

#[cfg(test)]
mod tests {
    use super::{
        FOCUS_GAIN, FOCUS_PERMANENT_LOSS, FOCUS_TRANSIENT_LOSS, FocusChange, FocusContext,
        FocusOwnership, PauseReason, decide, decide_json,
    };
    use crate::narration::Phase;

    fn playing() -> FocusContext {
        FocusContext::new(Phase::Playing)
    }

    #[test]
    fn transient_loss_pauses_playing_and_allows_one_resume() {
        let decision = decide(playing(), FocusChange::TransientLoss);
        assert!(decision.pause);
        assert!(!decision.resume);
        assert!(!decision.focus_held);
        assert!(decision.resume_after_focus);
        assert!(decision.paused_by_focus);
        let paused = FocusContext {
            phase: Phase::Paused,
            pause: PauseReason::Focus,
            focus: FocusOwnership::Lost {
                resume_on_gain: true,
            },
        };
        let gain = decide(paused, FocusChange::Gain);
        assert!(gain.resume);
        assert!(gain.focus_held);
        assert!(!gain.resume_after_focus);
        assert!(!gain.paused_by_focus);
    }

    #[test]
    fn transient_loss_while_user_paused_never_resumes() {
        let paused = FocusContext {
            phase: Phase::Paused,
            pause: PauseReason::User,
            focus: FocusOwnership::Lost {
                resume_on_gain: true,
            },
        };
        let decision = decide(paused, FocusChange::Gain);
        assert!(!decision.resume);
        assert!(!decision.resume_after_focus);
    }

    #[test]
    fn user_pause_between_loss_and_gain_blocks_resume() {
        let lost = decide(playing(), FocusChange::TransientLoss);
        assert!(lost.pause && lost.resume_after_focus);
        // A user Pause clears `resume_after_focus` before the gain arrives.
        let paused = FocusContext {
            phase: Phase::Paused,
            pause: PauseReason::User,
            focus: FocusOwnership::Lost {
                resume_on_gain: false,
            },
        };
        let gain = decide(paused, FocusChange::Gain);
        assert!(!gain.resume);
        assert!(gain.focus_held);
    }

    #[test]
    fn permanent_loss_never_resumes() {
        let loss = decide(playing(), FocusChange::PermanentLoss);
        assert!(loss.pause);
        assert!(!loss.resume_after_focus);
        let paused = FocusContext {
            phase: Phase::Paused,
            pause: PauseReason::None,
            focus: FocusOwnership::Lost {
                resume_on_gain: false,
            },
        };
        assert!(!decide(paused, FocusChange::Gain).resume);
    }

    #[test]
    fn loading_loss_keeps_the_previous_attribution() {
        let context = FocusContext::new(Phase::Loading);
        let decision = decide(context, FocusChange::TransientLoss);
        assert!(decision.pause);
        assert!(decision.resume_after_focus);
        assert!(!decision.paused_by_focus);
    }

    #[test]
    fn wire_spellings_round_trip() {
        for change in [
            FocusChange::TransientLoss,
            FocusChange::PermanentLoss,
            FocusChange::Gain,
        ] {
            assert_eq!(FocusChange::parse(change.as_str()), Some(change));
        }
        assert_eq!(FOCUS_TRANSIENT_LOSS, "transient-loss");
        assert_eq!(FOCUS_PERMANENT_LOSS, "permanent-loss");
        assert_eq!(FOCUS_GAIN, "gain");
    }

    #[test]
    fn json_loss_while_user_paused_returns_no_resume() {
        let request = serde_json::json!({
            "change": "transient-loss",
            "phase": "paused",
            "user_paused": true,
            "focus_lost": true,
            "resume_after_focus": true,
            "paused_by_focus": true,
            "focus_held": false,
        })
        .to_string();
        let response: serde_json::Value =
            serde_json::from_str(&decide_json(&request)).expect("decision is JSON");
        assert_eq!(response["pause"], false);
        assert_eq!(response["resume"], false);
        assert_eq!(response["focus_held"], false);
        assert_eq!(response["resume_after_focus"], true);
    }

    #[test]
    fn json_gain_after_transient_pause_resumes_once() {
        let request = serde_json::json!({
            "change": "gain",
            "phase": "paused",
            "user_paused": false,
            "focus_lost": true,
            "resume_after_focus": true,
            "paused_by_focus": true,
            "focus_held": false,
        })
        .to_string();
        let response: serde_json::Value =
            serde_json::from_str(&decide_json(&request)).expect("decision is JSON");
        assert_eq!(response["pause"], false);
        assert_eq!(response["resume"], true);
        assert_eq!(response["focus_held"], true);
        assert_eq!(response["resume_after_focus"], false);
        assert_eq!(response["paused_by_focus"], false);
    }

    #[test]
    fn malformed_json_never_resumes() {
        let response: serde_json::Value =
            serde_json::from_str(&decide_json("{")).expect("decision is JSON");
        assert!(response.get("error").is_some());
        assert!(response.get("resume").is_none());
    }

    #[test]
    fn java_focus_change_forwards_to_the_rust_decision() {
        let java = include_str!("../../android/AudioService.java");
        let start = java
            .find("private void handleFocusChange(int change)")
            .expect("handleFocusChange exists");
        let body = &java[start..];
        let end = body.find("\n    }\n").expect("handleFocusChange body ends");
        let body = &body[..end];
        assert!(body.contains("nativeFocusDecision"), "{body}");
        assert!(body.contains("decision.optBoolean(\"resume\""), "{body}");
        assert!(!body.contains("resumeAfterFocus = transientLoss"), "{body}");
        assert!(
            !body.contains("if (resumeAfterFocus && phase == Phase.PAUSED)"),
            "{body}"
        );
    }
}
