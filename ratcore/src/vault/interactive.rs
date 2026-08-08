//! Controlled semantic contracts for the interactive Vault batch.
//!
//! Callers retain text, documents, media identities, revisions, and effects.
//! Reducers produce typed intents and never authorize or persist them.

use super::{VaultPort, VaultPortBatch, catalog};

/// Effect-specific deterministic interactive projections derived from Arlan.
#[path = "interactive_ports.rs"]
mod ports;
pub use ports::{
    AmoState, CardGeometry, ColorDepthPreset, ControlPoint, GradientBar, InteractiveContext,
    InteractiveFrame, InteractivePortRequest, InteractiveSample, PointerMode, RevealDirection,
    project as project_interactive_ports,
};

const MAX_COORDINATE: i32 = 16_384;
const MAX_POINTS: u16 = 4_096;
const MAX_TEXT_GRAPHEMES: u16 = 4_096;
const MAX_ELAPSED_MILLIS: u32 = 60_000;

/// Reviewed interactive component identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum InteractiveEffect {
    /// `liquid-ui` card join.
    LiquidUi,
    /// `squircle` superellipse.
    Squircle,
    /// `cursors` decorative cursor mode.
    Cursors,
    /// `typer` grapheme phases.
    Typer,
    /// `color-depth` closed button techniques.
    ColorDepth,
    /// `ghosty-reveal` masked reveal.
    GhostyReveal,
    /// `dia-gradient` finite bars.
    DiaGradient,
    /// `vector-editor` bounded handles.
    VectorEditor,
    /// `amo` poster/video activation.
    Amo,
}

impl InteractiveEffect {
    /// Returns the stable Vault slug.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::LiquidUi => "liquid-ui",
            Self::Squircle => "squircle",
            Self::Cursors => "cursors",
            Self::Typer => "typer",
            Self::ColorDepth => "color-depth",
            Self::GhostyReveal => "ghosty-reveal",
            Self::DiaGradient => "dia-gradient",
            Self::VectorEditor => "vector-editor",
            Self::Amo => "amo",
        }
    }

    /// Finds the catalog row for this effect.
    #[must_use]
    pub fn contract(self) -> Option<&'static VaultPort> {
        catalog().iter().find(|port| {
            port.slug == self.slug() && port.batch == VaultPortBatch::InteractiveComponents
        })
    }
}

/// Stable controlled-interaction failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractiveError {
    /// Geometry or a finite parameter is malformed.
    InvalidGeometry,
    /// A point or grapheme budget is too large.
    OverCapacity,
    /// A caller snapshot revision is stale.
    StaleSnapshot,
    /// A transition is not valid for the current component state.
    InvalidTransition,
    /// A frame delta is too large.
    ElapsedOutOfRange,
    /// The requested effect is not in this batch.
    UnknownEffect,
}

/// Bounded geometry supplied by a renderer adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InteractiveGeometry {
    /// Origin x in renderer-normalized logical units.
    pub x: i32,
    /// Origin y in renderer-normalized logical units.
    pub y: i32,
    /// Width in logical units.
    pub width: u32,
    /// Height in logical units.
    pub height: u32,
}

impl InteractiveGeometry {
    /// Validates finite, non-zero geometry before layout mutation.
    pub const fn validate(self) -> Result<Self, InteractiveError> {
        if self.x.unsigned_abs() > MAX_COORDINATE as u32
            || self.y.unsigned_abs() > MAX_COORDINATE as u32
            || self.width == 0
            || self.height == 0
            || self.width > MAX_COORDINATE as u32
            || self.height > MAX_COORDINATE as u32
        {
            Err(InteractiveError::InvalidGeometry)
        } else {
            Ok(self)
        }
    }
}

/// Caller-owned controlled snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InteractiveSnapshot {
    /// Monotonic caller revision.
    pub revision: u64,
    /// Validated layout geometry.
    pub geometry: InteractiveGeometry,
    /// Bounded selected point/handle count.
    pub points: u16,
    /// Bounded text grapheme count.
    pub text_graphemes: u16,
    /// Whether the component is currently focused.
    pub focused: bool,
    /// Whether reduced motion is active.
    pub reduced_motion: bool,
}

impl InteractiveSnapshot {
    /// Validates a caller snapshot atomically.
    pub fn validate(self) -> Result<Self, InteractiveError> {
        self.geometry.validate()?;
        if self.points > MAX_POINTS || self.text_graphemes > MAX_TEXT_GRAPHEMES {
            return Err(InteractiveError::OverCapacity);
        }
        Ok(self)
    }
}

/// Logical input normalized by a renderer adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractiveInput {
    /// Pointer activation at logical coordinates.
    Pointer {
        /// Logical x coordinate.
        x: i32,
        /// Logical y coordinate.
        y: i32,
    },
    /// Keyboard activation.
    Activate,
    /// Keyboard cancel.
    Cancel,
    /// Focus entered.
    Focus,
    /// Focus left.
    Blur,
}

/// Non-authorizing intent returned to an application edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractiveIntent {
    /// Caller may propose a changed selection or handle position.
    ProposeChange,
    /// Caller may request media playback after attaching current authority facts.
    RequestPlay,
    /// Caller may request playback pause.
    RequestPause,
    /// Caller may request a reset.
    RequestReset,
    /// Caller may update focus projection.
    FocusChanged(bool),
    /// Input is not supported for this target.
    Unsupported,
}

/// Result of reducing one normalized input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InteractiveOutcome {
    /// The unchanged or accepted next snapshot.
    pub snapshot: InteractiveSnapshot,
    /// An optional non-authorizing caller intent.
    pub intent: Option<InteractiveIntent>,
}

/// Reduces one input against an exact caller revision.
pub fn reduce_interactive(
    effect: InteractiveEffect,
    snapshot: InteractiveSnapshot,
    expected_revision: u64,
    elapsed_millis: u32,
    input: InteractiveInput,
) -> Result<InteractiveOutcome, InteractiveError> {
    if effect.contract().is_none() {
        return Err(InteractiveError::UnknownEffect);
    }
    let snapshot = snapshot.validate()?;
    if snapshot.revision != expected_revision {
        return Err(InteractiveError::StaleSnapshot);
    }
    if elapsed_millis > MAX_ELAPSED_MILLIS {
        return Err(InteractiveError::ElapsedOutOfRange);
    }
    let (next, intent) = match input {
        InteractiveInput::Focus => (
            InteractiveSnapshot {
                focused: true,
                ..snapshot.clone()
            },
            Some(InteractiveIntent::FocusChanged(true)),
        ),
        InteractiveInput::Blur => (
            InteractiveSnapshot {
                focused: false,
                ..snapshot.clone()
            },
            Some(InteractiveIntent::FocusChanged(false)),
        ),
        InteractiveInput::Activate => (
            snapshot.clone(),
            Some(if matches!(effect, InteractiveEffect::Amo) {
                InteractiveIntent::RequestPlay
            } else {
                InteractiveIntent::ProposeChange
            }),
        ),
        InteractiveInput::Cancel => (snapshot.clone(), Some(InteractiveIntent::RequestReset)),
        InteractiveInput::Pointer { x, y } => {
            if x.unsigned_abs() > MAX_COORDINATE as u32 || y.unsigned_abs() > MAX_COORDINATE as u32
            {
                return Err(InteractiveError::InvalidGeometry);
            }
            (
                snapshot.clone(),
                if matches!(effect, InteractiveEffect::Amo) {
                    Some(InteractiveIntent::RequestPlay)
                } else if matches!(effect, InteractiveEffect::Cursors) {
                    Some(InteractiveIntent::Unsupported)
                } else {
                    Some(InteractiveIntent::ProposeChange)
                },
            )
        }
    };
    Ok(InteractiveOutcome {
        snapshot: next,
        intent,
    })
}

/// Renderer-owned projection grade.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractiveProjectionGrade {
    /// Semantic state only.
    SemanticOnly,
    /// Terminal approximation.
    TerminalApproximation,
    /// Browser interaction path.
    BrowserInteraction,
    /// Static/poster/description fallback.
    StaticFallback,
    /// Unsupported target operation.
    Unsupported,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> InteractiveSnapshot {
        InteractiveSnapshot {
            revision: 4,
            geometry: InteractiveGeometry {
                x: 0,
                y: 0,
                width: 100,
                height: 40,
            },
            points: 2,
            text_graphemes: 5,
            focused: false,
            reduced_motion: false,
        }
    }

    #[test]
    fn every_interactive_effect_has_a_catalog_contract() {
        let effects = [
            InteractiveEffect::LiquidUi,
            InteractiveEffect::Squircle,
            InteractiveEffect::Cursors,
            InteractiveEffect::Typer,
            InteractiveEffect::ColorDepth,
            InteractiveEffect::GhostyReveal,
            InteractiveEffect::DiaGradient,
            InteractiveEffect::VectorEditor,
            InteractiveEffect::Amo,
        ];
        assert!(
            effects
                .into_iter()
                .all(|effect| effect.contract().is_some())
        );
    }

    #[test]
    fn stale_or_bad_input_preserves_the_caller_snapshot() {
        let original = snapshot();
        let stale = reduce_interactive(
            InteractiveEffect::VectorEditor,
            original.clone(),
            3,
            1,
            InteractiveInput::Activate,
        );
        assert_eq!(stale, Err(InteractiveError::StaleSnapshot));
        assert_eq!(original.revision, 4);
    }

    #[test]
    fn malformed_graphemes_pointer_capture_loss_and_denial_preserve_authority() {
        let malformed = InteractiveSnapshot {
            geometry: InteractiveGeometry {
                width: 0,
                ..snapshot().geometry
            },
            ..snapshot()
        };
        assert_eq!(
            reduce_interactive(
                InteractiveEffect::Typer,
                malformed,
                4,
                1,
                InteractiveInput::Activate,
            ),
            Err(InteractiveError::InvalidGeometry)
        );
        let oversized = InteractiveSnapshot {
            text_graphemes: 4_097,
            ..snapshot()
        };
        assert_eq!(oversized.validate(), Err(InteractiveError::OverCapacity));
        let cancelled = reduce_interactive(
            InteractiveEffect::VectorEditor,
            snapshot(),
            4,
            1,
            InteractiveInput::Cancel,
        )
        .unwrap();
        assert_eq!(cancelled.intent, Some(InteractiveIntent::RequestReset));
        assert_eq!(cancelled.snapshot.revision, 4);
        let denied = project_interactive_ports(
            &InteractivePortRequest::Amo {
                state: AmoState {
                    hovered: true,
                    focused: true,
                    playing: false,
                    poster_available: true,
                    media_authorized: false,
                },
                activate: true,
            },
            InteractiveContext {
                revision: 4,
                expected_revision: 4,
                elapsed_millis: 1,
                reduced_motion: true,
            },
        )
        .unwrap();
        assert_eq!(denied.intent, Some(InteractiveIntent::Unsupported));
    }

    #[test]
    fn keyboard_and_activation_are_typed_non_authorizing_intents() {
        let outcome = reduce_interactive(
            InteractiveEffect::Amo,
            snapshot(),
            4,
            1,
            InteractiveInput::Activate,
        )
        .unwrap();
        assert_eq!(outcome.intent, Some(InteractiveIntent::RequestPlay));
    }
}
