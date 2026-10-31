//! Renderer-neutral animation intent, adapter projection, and parity evidence.
//!
//! This module is the functional core for animation parity. It accepts only
//! in-memory data, explicit elapsed-time inputs, and renderer labels; it never
//! reads clocks, files, terminal handles, browser APIs, or environment state.

use std::time::Duration;

const EASING_LINEAR: &str = "linear";
const EASING_QUAD_IN: &str = "quad-in";
const EASING_QUAD_OUT: &str = "quad-out";
const EFFECT_FADE: &str = "fade";
const EFFECT_HIGHLIGHT: &str = "highlight";
const EFFECT_SLIDE: &str = "slide";
const PLAYBACK_ONCE: &str = "once";
const REDUCED_FULL_MOTION: &str = "full-motion";
const REDUCED_NOOP: &str = "noop";
const REDUCED_SHORTEN: &str = "shorten";
const REDUCED_SIMPLIFY: &str = "simplify";
const REDUCED_SNAP: &str = "snap";
const RENDERER_METEORITE_CSS: &str = "meteorite-css";
const RENDERER_MISSING: &str = "missing-adapter";
const RENDERER_SUBWAYRAT_TACHYONFX: &str = "subwayrat-tachyonfx";
const SNAP_FAMILY: &str = "reduced-motion-snap";
const SIMPLIFIED_SUFFIX: &str = ":simplified";
const NOOP_DIAGNOSTIC_SUBJECT: &str = "reduced_motion";
const HASH_SEPARATOR: &str = "|";
const ZERO_PROGRESS: NormalizedAnimationProgress = NormalizedAnimationProgress::ZERO;
const FULL_PROGRESS: NormalizedAnimationProgress = NormalizedAnimationProgress::FULL;
const FULL_PROGRESS_U64: u64 = 10_000;
const REDUCED_MOTION_SHORTEN_DIVISOR: u32 = 2;
const EMPTY_ISSUE_BOUND: usize = 0;
const SINGLE_ISSUE_BOUND: usize = 1;
const INTENT_ISSUE_BOUND: usize = 5;
const PROJECTION_ISSUE_BOUND: usize = 2;
const KNOWN_EFFECTS: &[&str] = &[EFFECT_FADE, EFFECT_HIGHLIGHT, EFFECT_SLIDE];
const KNOWN_EASINGS: &[&str] = &[EASING_LINEAR, EASING_QUAD_IN, EASING_QUAD_OUT];
const KNOWN_PLAYBACK_POLICIES: &[&str] = &[PLAYBACK_ONCE];
const KNOWN_REDUCED_MOTION: &[&str] = &[
    REDUCED_FULL_MOTION,
    REDUCED_NOOP,
    REDUCED_SHORTEN,
    REDUCED_SIMPLIFY,
    REDUCED_SNAP,
];

/// Stable diagnostic code for animation validation and projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AnimationDiagnosticCode {
    /// Required animation ID, effect family, or target scope is missing.
    MissingRequiredField,
    /// Duration is zero or otherwise unusable.
    InvalidTiming,
    /// Clip, identity, or required typed player value is malformed.
    InvalidClip,
    /// Accepted logical time cannot move backwards.
    TimeRegression,
    /// Input is not valid for the current player phase.
    InvalidTransition,
    /// Arithmetic overflow would make lifecycle output nondeterministic.
    ArithmeticOverflow,
    /// Easing name is not in the accepted vocabulary.
    UnknownEasing,
    /// Effect family is not in the shared semantic vocabulary.
    UnsupportedEffectFamily,
    /// Playback policy is not supported by the shared reducer.
    UnsupportedPlaybackPolicy,
    /// Animation ID appears more than once in the same validation set.
    DuplicateAnimationId,
    /// The renderer adapter cannot project the shared request.
    MissingAdapterSupport,
    /// Reduced motion intentionally produced a no-op projection.
    ReducedMotionNoop,
}

/// Deterministic animation diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationDiagnostic {
    /// Stable diagnostic code.
    pub code: AnimationDiagnosticCode,
    /// Animation ID or fallback subject.
    pub animation_id: String,
    /// Field or renderer that triggered the diagnostic.
    pub subject: String,
    /// Human-readable diagnostic text.
    pub message: String,
}

impl AnimationDiagnostic {
    fn new(
        code: AnimationDiagnosticCode,
        animation_id: impl Into<String>,
        subject: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            animation_id: animation_id.into(),
            subject: subject.into(),
            message: message.into(),
        }
    }
}

/// Normalized animation progress in inclusive ten-thousandths `0..=10_000`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NormalizedAnimationProgress(u32);

impl NormalizedAnimationProgress {
    /// No progress.
    pub const ZERO: Self = Self(0);
    /// Complete progress.
    pub const FULL: Self = Self(10_000);

    /// Validates a ten-thousandth progress value.
    pub const fn try_new(value: u32) -> Result<Self, AnimationProgressError> {
        if value <= Self::FULL.0 {
            Ok(Self(value))
        } else {
            Err(AnimationProgressError { value })
        }
    }

    /// Returns the exact ten-thousandth scalar.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl std::fmt::Display for NormalizedAnimationProgress {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

/// Rejected normalized animation progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnimationProgressError {
    /// Rejected ten-thousandth value.
    pub value: u32,
}

impl std::fmt::Display for AnimationProgressError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "animation progress {} exceeds 10_000",
            self.value
        )
    }
}

impl std::error::Error for AnimationProgressError {}

/// Renderer-neutral animation intent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationIntent {
    /// Stable animation ID.
    pub animation_id: String,
    /// Semantic effect family, such as `fade`, `highlight`, or `slide`.
    pub effect_family: String,
    /// Renderer-neutral target scope ID.
    pub target_scope: String,
    /// Positive animation duration.
    duration: Duration,
    /// Nonnegative animation delay.
    delay: Duration,
    /// Easing vocabulary value.
    pub easing: String,
    /// Playback policy vocabulary value.
    pub playback_policy: String,
    /// Reduced-motion strategy vocabulary value.
    pub reduced_motion: String,
}

impl AnimationIntent {
    /// Creates an animation intent with deterministic defaults.
    #[must_use]
    pub fn new(
        animation_id: impl Into<String>,
        effect_family: impl Into<String>,
        target_scope: impl Into<String>,
        duration: Duration,
    ) -> Result<Self, AnimationTimingError> {
        if duration.is_zero() {
            return Err(AnimationTimingError::ZeroDuration);
        }
        Ok(Self {
            animation_id: animation_id.into(),
            effect_family: effect_family.into(),
            target_scope: target_scope.into(),
            duration,
            delay: Duration::ZERO,
            easing: EASING_LINEAR.to_string(),
            playback_policy: PLAYBACK_ONCE.to_string(),
            reduced_motion: REDUCED_FULL_MOTION.to_string(),
        })
    }

    /// Creates an intent from a compatibility duration in milliseconds.
    #[must_use]
    pub fn new_ms(
        animation_id: impl Into<String>,
        effect_family: impl Into<String>,
        target_scope: impl Into<String>,
        duration_ms: u32,
    ) -> Result<Self, AnimationTimingError> {
        Self::new(
            animation_id,
            effect_family,
            target_scope,
            Duration::from_millis(u64::from(duration_ms)),
        )
    }

    /// Returns the positive animation duration.
    #[must_use]
    pub const fn duration(&self) -> Duration {
        self.duration
    }

    /// Returns the nonnegative animation delay.
    #[must_use]
    pub const fn delay(&self) -> Duration {
        self.delay
    }

    /// Sets a nonnegative delay.
    #[must_use]
    pub fn with_delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Sets a compatibility delay in explicit milliseconds.
    #[must_use]
    pub fn with_delay_ms(self, delay_ms: u32) -> Self {
        self.with_delay(Duration::from_millis(u64::from(delay_ms)))
    }

    /// Sets the easing vocabulary value.
    #[must_use]
    pub fn with_easing(mut self, easing: impl Into<String>) -> Self {
        self.easing = easing.into();
        self
    }

    /// Sets the playback policy vocabulary value.
    #[must_use]
    pub fn with_playback_policy(mut self, playback_policy: impl Into<String>) -> Self {
        self.playback_policy = playback_policy.into();
        self
    }

    /// Sets the reduced-motion strategy vocabulary value.
    #[must_use]
    pub fn with_reduced_motion(mut self, reduced_motion: impl Into<String>) -> Self {
        self.reduced_motion = reduced_motion.into();
        self
    }
}

/// Rejected animation timing input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationTimingError {
    /// Duration was zero.
    ZeroDuration,
}

impl std::fmt::Display for AnimationTimingError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("animation duration must be greater than zero")
    }
}

impl std::error::Error for AnimationTimingError {}

/// Raw millisecond timing DTO retained at compatibility boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawAnimationTiming {
    /// Duration encoded in milliseconds.
    pub duration_ms: u32,
    /// Delay encoded in milliseconds.
    pub delay_ms: u32,
}

impl RawAnimationTiming {
    /// Atomically validates the complete raw timing record.
    pub fn validate(self) -> Result<(Duration, Duration), AnimationTimingError> {
        let duration = Duration::from_millis(u64::from(self.duration_ms));
        if duration.is_zero() {
            return Err(AnimationTimingError::ZeroDuration);
        }
        Ok((duration, Duration::from_millis(u64::from(self.delay_ms))))
    }
}

/// One shared effect request emitted by the reducer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationEffectRequest {
    /// Stable animation ID.
    pub animation_id: String,
    /// Semantic effect family.
    pub effect_family: String,
    /// Renderer-neutral target scope.
    pub target_scope: String,
    /// Normalized progress in ten-thousandths, from `0` to `10_000`.
    pub progress: NormalizedAnimationProgress,
}

/// Shared animation progress after one explicit reducer step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationProgress {
    /// Stable animation ID.
    pub animation_id: String,
    /// Normalized progress in ten-thousandths, from `0` to `10_000`.
    pub progress: NormalizedAnimationProgress,
    /// Whether the shared timeline reached completion.
    pub completed: bool,
    /// Effect requests available to renderer adapters.
    pub emitted_effects: Vec<AnimationEffectRequest>,
    /// Deterministic reducer diagnostics.
    pub diagnostics: Vec<AnimationDiagnostic>,
}

impl AnimationProgress {
    /// Returns true when no diagnostics were emitted.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

/// Validation report for a set of shared animation intents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationValidationReport {
    /// Deterministic validation diagnostics.
    pub diagnostics: Vec<AnimationDiagnostic>,
    /// Intents sorted by stable animation ID.
    pub intents: Vec<AnimationIntent>,
}

impl AnimationValidationReport {
    /// Returns true when all intents are accepted.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

/// Renderer adapter target for projecting shared animation requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationRendererAdapter {
    /// Subwayrat terminal projection through a TachyonFX-owned adapter.
    SubwayratTachyonFx,
    /// Meteorite DOM projection through Dioxus state and CSS classes/variables.
    MeteoriteCss,
    /// Deliberately unavailable adapter used for fail-closed diagnostics.
    Missing,
}

impl AnimationRendererAdapter {
    /// Stable renderer label used in parity evidence.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::SubwayratTachyonFx => RENDERER_SUBWAYRAT_TACHYONFX,
            Self::MeteoriteCss => RENDERER_METEORITE_CSS,
            Self::Missing => RENDERER_MISSING,
        }
    }
}

/// Renderer-owned animation projection request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererAnimationRequest {
    /// Stable animation ID.
    pub animation_id: String,
    /// Renderer label.
    pub renderer: String,
    /// Renderer-owned implementation hint.
    pub implementation: String,
    /// Target scope after adapter mapping.
    pub target_scope: String,
    /// Normalized progress in ten-thousandths.
    pub progress: NormalizedAnimationProgress,
}

/// Projection result for one renderer adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererAnimationProjection {
    /// Renderer label.
    pub renderer: String,
    /// Projected renderer requests.
    pub requests: Vec<RendererAnimationRequest>,
    /// Projection diagnostics.
    pub diagnostics: Vec<AnimationDiagnostic>,
}

impl RendererAnimationProjection {
    /// Returns true when no projection diagnostics were emitted.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

/// Deterministic animation parity evidence row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationProjectionEvidence {
    /// Fixture ID associated with the projection.
    pub fixture_id: String,
    /// Renderer label.
    pub renderer: String,
    /// BLAKE3 hash of the shared logical state.
    pub shared_state_hash: String,
    /// BLAKE3 hash of the renderer projection snapshot.
    pub logical_snapshot_hash: String,
    /// Renderer artifact path or generated fixture path.
    pub artifact_path: String,
    /// BLAKE3 hash of the renderer artifact material.
    pub artifact_hash: String,
    /// Deterministic diagnostics summary.
    pub diagnostics: Vec<String>,
    /// Documented divergence reason when visuals differ.
    pub divergence_reason: String,
}

const PLAYER_EVENT_LIMIT: usize = 8;

/// Distinct stable animation identity for the clockless player.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnimationId(String);

impl AnimationId {
    /// Builds an animation identity from non-whitespace text.
    pub fn try_new(value: impl Into<String>) -> Result<Self, AnimationIdentityError> {
        let value = value.into();
        if value.trim().is_empty() {
            Err(AnimationIdentityError {
                subject: "animation_id",
            })
        } else {
            Ok(Self(value))
        }
    }

    /// Returns the stable identity text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Distinct stable animation target identity for the clockless player.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnimationTargetId(String);

impl AnimationTargetId {
    /// Builds a target identity from non-whitespace text.
    pub fn try_new(value: impl Into<String>) -> Result<Self, AnimationIdentityError> {
        let value = value.into();
        if value.trim().is_empty() {
            Err(AnimationIdentityError {
                subject: "target_id",
            })
        } else {
            Ok(Self(value))
        }
    }

    /// Returns the stable target identity text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Rejected typed animation identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnimationIdentityError {
    /// Identity field that failed validation.
    pub subject: &'static str,
}

/// Caller-supplied logical animation time.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnimationTime(u64);

impl AnimationTime {
    /// Builds a logical time from explicit milliseconds.
    #[must_use]
    pub const fn from_millis(value: u64) -> Self {
        Self(value)
    }

    /// Returns the raw logical-millisecond value at adapter boundaries.
    #[must_use]
    pub const fn as_millis(self) -> u64 {
        self.0
    }

    fn checked_add_delay(self, delay: AnimationDelay) -> Option<Self> {
        self.0.checked_add(delay.as_millis()).map(Self)
    }
}

/// Positive logical animation duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnimationDuration(u64);

impl AnimationDuration {
    /// Builds a positive logical duration from explicit milliseconds.
    pub const fn try_millis(value: u64) -> Result<Self, AnimationTimingError> {
        if value == 0 {
            Err(AnimationTimingError::ZeroDuration)
        } else {
            Ok(Self(value))
        }
    }

    /// Returns the raw logical-millisecond value at adapter boundaries.
    #[must_use]
    pub const fn as_millis(self) -> u64 {
        self.0
    }
}

/// Nonnegative logical delay or accumulated pause duration.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnimationDelay(u64);

impl AnimationDelay {
    /// Builds a nonnegative delay from explicit milliseconds.
    #[must_use]
    pub const fn from_millis(value: u64) -> Self {
        Self(value)
    }

    /// Returns the raw logical-millisecond value at adapter boundaries.
    #[must_use]
    pub const fn as_millis(self) -> u64 {
        self.0
    }
}

/// Typed easing vocabulary for player samples.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationEasing {
    /// Linear timeline progress.
    Linear,
    /// Quadratic ease-in over one iteration.
    QuadIn,
    /// Quadratic ease-out over one iteration.
    QuadOut,
}

/// Iteration direction policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationDirection {
    /// Progress moves from zero to full.
    Forward,
    /// Progress moves from full to zero.
    Reverse,
    /// Odd-numbered iterations move in reverse.
    PingPong,
}

/// Finite playback policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationPlayback {
    /// One forward iteration.
    Once,
    /// A finite iteration count with an explicit direction policy.
    Repeat {
        /// Number of iterations. Must be greater than zero.
        iterations: u32,
        /// Direction policy for those iterations.
        direction: AnimationDirection,
    },
}

impl AnimationPlayback {
    /// Builds a finite repeat policy.
    pub const fn repeat(
        iterations: u32,
        direction: AnimationDirection,
    ) -> Result<Self, AnimationPlaybackError> {
        if iterations == 0 {
            Err(AnimationPlaybackError::ZeroIterations)
        } else {
            Ok(Self::Repeat {
                iterations,
                direction,
            })
        }
    }

    fn iterations(self) -> u32 {
        match self {
            Self::Once => 1,
            Self::Repeat { iterations, .. } => iterations,
        }
    }

    fn direction_for(self, iteration_index: u32) -> AnimationDirection {
        match self {
            Self::Once => AnimationDirection::Forward,
            Self::Repeat {
                direction: AnimationDirection::PingPong,
                ..
            } if iteration_index % 2 == 1 => AnimationDirection::Reverse,
            Self::Repeat { direction, .. } => direction,
        }
    }
}

/// Rejected playback policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationPlaybackError {
    /// Finite playback must have at least one iteration.
    ZeroIterations,
}

/// Caller-supplied motion preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationMotionPreference {
    /// Use normal motion.
    FullMotion,
    /// Apply the clip's reduced-motion policy.
    ReducedMotion,
}

/// Clip-level reduced-motion policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationReducedMotionPolicy {
    /// Preserve the normal timeline.
    FullMotion,
    /// Complete immediately and emit a snap sample.
    Snap,
    /// Use half duration, never less than one logical millisecond.
    Shorten,
    /// Keep timeline duration but mark the sample as simplified.
    Simplify,
    /// Complete immediately with no renderer sample.
    Noop,
}

/// Immutable renderer-neutral animation clip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationClip {
    /// Stable animation identity.
    pub animation_id: AnimationId,
    /// Stable target identity.
    pub target_id: AnimationTargetId,
    /// Semantic effect family. Renderers own implementation mapping.
    pub effect_family: String,
    /// Positive active duration for each iteration.
    pub duration: AnimationDuration,
    /// Nonnegative delay before active progress.
    pub delay: AnimationDelay,
    /// Typed easing policy.
    pub easing: AnimationEasing,
    /// Finite playback policy.
    pub playback: AnimationPlayback,
    /// Clip-level reduced-motion policy.
    pub reduced_motion: AnimationReducedMotionPolicy,
}

impl AnimationClip {
    /// Builds an immutable clip from typed identities and a positive duration.
    pub fn new(
        animation_id: AnimationId,
        target_id: AnimationTargetId,
        effect_family: impl Into<String>,
        duration: AnimationDuration,
    ) -> Result<Self, AnimationIdentityError> {
        let effect_family = effect_family.into();
        if effect_family.trim().is_empty() {
            return Err(AnimationIdentityError {
                subject: "effect_family",
            });
        }
        Ok(Self {
            animation_id,
            target_id,
            effect_family,
            duration,
            delay: AnimationDelay::from_millis(0),
            easing: AnimationEasing::Linear,
            playback: AnimationPlayback::Once,
            reduced_motion: AnimationReducedMotionPolicy::FullMotion,
        })
    }

    /// Sets the nonnegative delay.
    #[must_use]
    pub const fn with_delay(mut self, delay: AnimationDelay) -> Self {
        self.delay = delay;
        self
    }

    /// Sets the easing policy.
    #[must_use]
    pub const fn with_easing(mut self, easing: AnimationEasing) -> Self {
        self.easing = easing;
        self
    }

    /// Sets the finite playback policy.
    #[must_use]
    pub const fn with_playback(mut self, playback: AnimationPlayback) -> Self {
        self.playback = playback;
        self
    }

    /// Sets the reduced-motion policy.
    #[must_use]
    pub const fn with_reduced_motion(mut self, policy: AnimationReducedMotionPolicy) -> Self {
        self.reduced_motion = policy;
        self
    }

    fn total_active_millis(&self) -> Option<u64> {
        self.duration
            .as_millis()
            .checked_mul(u64::from(self.playback.iterations()))
    }
}

/// Accepted player phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationPlayerPhase {
    /// Player exists but has not started.
    Idle,
    /// Player has started and is waiting for delay to elapse.
    Delayed,
    /// Player is accepting tick inputs.
    Running,
    /// Player is paused by explicit caller input.
    Paused,
    /// Player completed and does not restart from ticks.
    Completed,
    /// Player was cancelled by explicit caller input.
    Cancelled,
}

/// Clockless animation player state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationPlayer {
    /// Immutable accepted clip.
    pub clip: AnimationClip,
    /// Current lifecycle phase.
    pub phase: AnimationPlayerPhase,
    accepted_time: AnimationTime,
    started_at: Option<AnimationTime>,
    paused_at: Option<AnimationTime>,
    total_paused: AnimationDelay,
    completed_iterations: u32,
    motion_preference: AnimationMotionPreference,
}

impl AnimationPlayer {
    /// Creates an idle player for an immutable clip.
    #[must_use]
    pub fn new(clip: AnimationClip) -> Self {
        Self {
            clip,
            phase: AnimationPlayerPhase::Idle,
            accepted_time: AnimationTime::from_millis(0),
            started_at: None,
            paused_at: None,
            total_paused: AnimationDelay::from_millis(0),
            completed_iterations: 0,
            motion_preference: AnimationMotionPreference::FullMotion,
        }
    }

    /// Returns the last accepted logical time.
    #[must_use]
    pub const fn accepted_time(&self) -> AnimationTime {
        self.accepted_time
    }

    /// Returns completed iteration count.
    #[must_use]
    pub const fn completed_iterations(&self) -> u32 {
        self.completed_iterations
    }
}

/// Clockless player input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationPlayerInput {
    /// Start the player at an explicit logical time.
    Start {
        /// Caller-supplied logical time.
        time: AnimationTime,
        /// Caller-supplied motion preference.
        motion_preference: AnimationMotionPreference,
    },
    /// Advance with caller-supplied logical time.
    Tick {
        /// Caller-supplied logical time.
        time: AnimationTime,
    },
    /// Pause at caller-supplied logical time.
    Pause {
        /// Caller-supplied logical time.
        time: AnimationTime,
    },
    /// Resume at caller-supplied logical time.
    Resume {
        /// Caller-supplied logical time.
        time: AnimationTime,
    },
    /// Cancel at caller-supplied logical time.
    Cancel {
        /// Caller-supplied logical time.
        time: AnimationTime,
    },
    /// Apply a new caller-supplied motion preference.
    MotionPreferenceChanged {
        /// Caller-supplied logical time.
        time: AnimationTime,
        /// New caller-supplied motion preference.
        motion_preference: AnimationMotionPreference,
    },
}

impl AnimationPlayerInput {
    fn time(self) -> AnimationTime {
        match self {
            Self::Start { time, .. }
            | Self::Tick { time }
            | Self::Pause { time }
            | Self::Resume { time }
            | Self::Cancel { time }
            | Self::MotionPreferenceChanged { time, .. } => time,
        }
    }
}

/// Renderer-neutral player sample.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationSample {
    /// Stable animation identity.
    pub animation_id: AnimationId,
    /// Stable target identity.
    pub target_id: AnimationTargetId,
    /// Semantic effect family after reduced-motion policy.
    pub effect_family: String,
    /// Eased iteration progress.
    pub progress: NormalizedAnimationProgress,
    /// Zero-based active iteration index.
    pub iteration: u32,
    /// Effective direction for this sample.
    pub direction: AnimationDirection,
}

/// Deterministic lifecycle event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationLifecycleEvent {
    /// Player started.
    Started {
        /// Caller-supplied logical time of the start input.
        time: AnimationTime,
    },
    /// One iteration completed. Iteration is one-based.
    IterationCompleted {
        /// One-based completed iteration index.
        iteration: u32,
    },
    /// More iteration events crossed than the event bound allowed.
    IterationsSkipped {
        /// Number of additional completed iterations summarized.
        count: u32,
    },
    /// Player paused.
    Paused {
        /// Caller-supplied logical time of the pause input.
        time: AnimationTime,
    },
    /// Player resumed.
    Resumed {
        /// Caller-supplied logical time of the resume input.
        time: AnimationTime,
    },
    /// Player cancelled.
    Cancelled {
        /// Caller-supplied logical time of the cancel input.
        time: AnimationTime,
    },
    /// Motion preference was applied.
    MotionPreferenceApplied {
        /// Applied preference.
        preference: AnimationMotionPreference,
    },
    /// Player completed.
    Completed {
        /// Caller-supplied logical time that completed the player.
        time: AnimationTime,
    },
}

/// Scheduling intent returned to caller-owned shells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationScheduleIntent {
    /// No more scheduler work is requested.
    NoWork,
    /// Redraw once for a state/sample change.
    Redraw,
    /// Continue timeline service.
    Continue,
    /// Wake at a specific logical time.
    WakeAt(AnimationTime),
}

/// Output from one accepted or rejected player input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationPlayerOutcome {
    /// Accepted or preserved player state.
    pub player: AnimationPlayer,
    /// Renderer-neutral samples.
    pub samples: Vec<AnimationSample>,
    /// Deterministic lifecycle events.
    pub events: Vec<AnimationLifecycleEvent>,
    /// Deterministic diagnostics.
    pub diagnostics: Vec<AnimationDiagnostic>,
    /// Caller-owned scheduling request.
    pub schedule_intent: AnimationScheduleIntent,
}

impl AnimationPlayerOutcome {
    /// Returns true when no diagnostics were emitted.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

/// Reduces one clockless animation-player input without host effects.
#[must_use]
pub fn reduce_animation_player(
    player: &AnimationPlayer,
    input: AnimationPlayerInput,
) -> AnimationPlayerOutcome {
    if player.started_at.is_some() && input.time() < player.accepted_time {
        return invalid_player_outcome(
            player,
            AnimationDiagnosticCode::TimeRegression,
            "time",
            "animation logical time cannot regress",
        );
    }
    match input {
        AnimationPlayerInput::Start {
            time,
            motion_preference,
        } => reduce_player_start(player, time, motion_preference),
        AnimationPlayerInput::Tick { time } => reduce_player_tick(player, time),
        AnimationPlayerInput::Pause { time } => reduce_player_pause(player, time),
        AnimationPlayerInput::Resume { time } => reduce_player_resume(player, time),
        AnimationPlayerInput::Cancel { time } => reduce_player_cancel(player, time),
        AnimationPlayerInput::MotionPreferenceChanged {
            time,
            motion_preference,
        } => reduce_player_motion_preference(player, time, motion_preference),
    }
}

fn reduce_player_start(
    player: &AnimationPlayer,
    time: AnimationTime,
    motion_preference: AnimationMotionPreference,
) -> AnimationPlayerOutcome {
    if player.phase != AnimationPlayerPhase::Idle {
        return invalid_transition(player, "start input requires an idle player");
    }
    if player.clip.total_active_millis().is_none() {
        return invalid_player_outcome(
            player,
            AnimationDiagnosticCode::ArithmeticOverflow,
            "playback",
            "animation playback duration overflowed",
        );
    }
    let mut next = player.clone();
    next.accepted_time = time;
    next.started_at = Some(time);
    next.motion_preference = motion_preference;
    next.phase = AnimationPlayerPhase::Running;
    let mut events = vec![AnimationLifecycleEvent::Started { time }];
    apply_motion_or_evaluate(next, time, &mut events)
}

fn reduce_player_tick(player: &AnimationPlayer, time: AnimationTime) -> AnimationPlayerOutcome {
    match player.phase {
        AnimationPlayerPhase::Delayed | AnimationPlayerPhase::Running => {
            let mut next = player.clone();
            next.accepted_time = time;
            evaluate_player_at_time(next, time, Vec::new())
        }
        _ => invalid_transition(player, "tick input requires a delayed or running player"),
    }
}

fn reduce_player_pause(player: &AnimationPlayer, time: AnimationTime) -> AnimationPlayerOutcome {
    match player.phase {
        AnimationPlayerPhase::Delayed | AnimationPlayerPhase::Running => {
            let mut next = player.clone();
            next.accepted_time = time;
            let outcome = evaluate_player_at_time(next, time, Vec::new());
            if outcome.player.phase == AnimationPlayerPhase::Completed {
                return outcome;
            }
            let mut paused = outcome.player;
            paused.phase = AnimationPlayerPhase::Paused;
            paused.paused_at = Some(time);
            // Iterations crossed before the pause are reported now: `completed_iterations`
            // has already advanced, so they would never be emitted later.
            let mut events = outcome.events;
            events.push(AnimationLifecycleEvent::Paused { time });
            AnimationPlayerOutcome {
                player: paused,
                samples: outcome.samples,
                events,
                diagnostics: outcome.diagnostics,
                schedule_intent: AnimationScheduleIntent::NoWork,
            }
        }
        _ => invalid_transition(player, "pause input requires a delayed or running player"),
    }
}

fn reduce_player_resume(player: &AnimationPlayer, time: AnimationTime) -> AnimationPlayerOutcome {
    if player.phase != AnimationPlayerPhase::Paused {
        return invalid_transition(player, "resume input requires a paused player");
    }
    let Some(paused_at) = player.paused_at else {
        return invalid_transition(player, "paused player is missing pause time");
    };
    let Some(paused_delta) = time.as_millis().checked_sub(paused_at.as_millis()) else {
        return invalid_player_outcome(
            player,
            AnimationDiagnosticCode::TimeRegression,
            "time",
            "resume time cannot precede pause time",
        );
    };
    let Some(total_paused) = player.total_paused.as_millis().checked_add(paused_delta) else {
        return invalid_player_outcome(
            player,
            AnimationDiagnosticCode::ArithmeticOverflow,
            "pause",
            "animation pause accounting overflowed",
        );
    };
    let mut next = player.clone();
    next.accepted_time = time;
    next.paused_at = None;
    next.total_paused = AnimationDelay::from_millis(total_paused);
    next.phase = AnimationPlayerPhase::Running;
    // A reduced-motion change made while paused only takes effect here.
    let mut events = vec![AnimationLifecycleEvent::Resumed { time }];
    apply_motion_or_evaluate(next, time, &mut events)
}

fn reduce_player_cancel(player: &AnimationPlayer, time: AnimationTime) -> AnimationPlayerOutcome {
    match player.phase {
        AnimationPlayerPhase::Delayed
        | AnimationPlayerPhase::Running
        | AnimationPlayerPhase::Paused => {
            let mut next = player.clone();
            next.accepted_time = time;
            next.phase = AnimationPlayerPhase::Cancelled;
            next.paused_at = None;
            AnimationPlayerOutcome {
                player: next,
                samples: Vec::new(),
                events: vec![AnimationLifecycleEvent::Cancelled { time }],
                diagnostics: Vec::new(),
                schedule_intent: AnimationScheduleIntent::NoWork,
            }
        }
        _ => invalid_transition(player, "cancel input requires an active player"),
    }
}

fn reduce_player_motion_preference(
    player: &AnimationPlayer,
    time: AnimationTime,
    motion_preference: AnimationMotionPreference,
) -> AnimationPlayerOutcome {
    match player.phase {
        AnimationPlayerPhase::Delayed
        | AnimationPlayerPhase::Running
        | AnimationPlayerPhase::Paused => {
            let mut next = player.clone();
            next.accepted_time = time;
            next.motion_preference = motion_preference;
            let mut events = vec![AnimationLifecycleEvent::MotionPreferenceApplied {
                preference: motion_preference,
            }];
            if player.phase == AnimationPlayerPhase::Paused {
                return AnimationPlayerOutcome {
                    player: next,
                    samples: Vec::new(),
                    events,
                    diagnostics: Vec::new(),
                    schedule_intent: AnimationScheduleIntent::NoWork,
                };
            }
            apply_motion_or_evaluate(next, time, &mut events)
        }
        _ => invalid_transition(player, "motion preference input requires an active player"),
    }
}

fn apply_motion_or_evaluate(
    mut player: AnimationPlayer,
    time: AnimationTime,
    events: &mut Vec<AnimationLifecycleEvent>,
) -> AnimationPlayerOutcome {
    if player.motion_preference == AnimationMotionPreference::ReducedMotion {
        match player.clip.reduced_motion {
            AnimationReducedMotionPolicy::Noop => {
                player.phase = AnimationPlayerPhase::Completed;
                player.completed_iterations = player.clip.playback.iterations();
                return AnimationPlayerOutcome {
                    player,
                    samples: Vec::new(),
                    events: events.clone(),
                    diagnostics: vec![AnimationDiagnostic::new(
                        AnimationDiagnosticCode::ReducedMotionNoop,
                        NOOP_DIAGNOSTIC_SUBJECT,
                        "reduced_motion",
                        "reduced motion produced a deterministic no-op",
                    )],
                    schedule_intent: AnimationScheduleIntent::NoWork,
                };
            }
            AnimationReducedMotionPolicy::Snap => {
                player.phase = AnimationPlayerPhase::Completed;
                player.completed_iterations = player.clip.playback.iterations();
                let sample = player_sample(
                    &player,
                    FULL_PROGRESS,
                    player.clip.playback.iterations().saturating_sub(1),
                    AnimationDirection::Forward,
                    SNAP_FAMILY.to_string(),
                );
                events.push(AnimationLifecycleEvent::Completed { time });
                return AnimationPlayerOutcome {
                    player,
                    samples: vec![sample],
                    events: events.clone(),
                    diagnostics: Vec::new(),
                    schedule_intent: AnimationScheduleIntent::NoWork,
                };
            }
            AnimationReducedMotionPolicy::FullMotion
            | AnimationReducedMotionPolicy::Shorten
            | AnimationReducedMotionPolicy::Simplify => {}
        }
    }
    evaluate_player_at_time(player, time, events.clone())
}

fn evaluate_player_at_time(
    mut player: AnimationPlayer,
    time: AnimationTime,
    mut events: Vec<AnimationLifecycleEvent>,
) -> AnimationPlayerOutcome {
    let Some(active_elapsed) = active_elapsed_millis(&player, time) else {
        return invalid_player_outcome(
            &player,
            AnimationDiagnosticCode::InvalidTransition,
            "start",
            "player has no accepted start time",
        );
    };
    let duration = effective_player_duration(&player);
    let Some(total_duration) = duration.checked_mul(u64::from(player.clip.playback.iterations()))
    else {
        return invalid_player_outcome(
            &player,
            AnimationDiagnosticCode::ArithmeticOverflow,
            "playback",
            "animation playback duration overflowed",
        );
    };

    if active_elapsed == 0 && delay_is_active(&player, time) {
        player.phase = AnimationPlayerPhase::Delayed;
        let schedule_intent = delay_wake_intent(&player);
        let sample = sample_for_active_elapsed(&player, 0, duration);
        return AnimationPlayerOutcome {
            schedule_intent,
            player,
            samples: vec![sample],
            events,
            diagnostics: Vec::new(),
        };
    }

    let bounded_elapsed = active_elapsed.min(total_duration);
    let new_completed_iterations = completed_iterations_for(bounded_elapsed, duration, &player);
    append_iteration_events(
        &mut events,
        player.completed_iterations,
        new_completed_iterations,
    );
    player.completed_iterations = new_completed_iterations;
    let completed = active_elapsed >= total_duration;
    if completed {
        player.phase = AnimationPlayerPhase::Completed;
        events.push(AnimationLifecycleEvent::Completed { time });
    } else {
        player.phase = AnimationPlayerPhase::Running;
    }
    let sample = sample_for_active_elapsed(&player, bounded_elapsed, duration);
    let schedule_intent = if completed {
        AnimationScheduleIntent::NoWork
    } else {
        AnimationScheduleIntent::Continue
    };
    AnimationPlayerOutcome {
        player,
        samples: vec![sample],
        events,
        diagnostics: Vec::new(),
        schedule_intent,
    }
}

fn active_elapsed_millis(player: &AnimationPlayer, time: AnimationTime) -> Option<u64> {
    let start = player.started_at?;
    let elapsed = time.as_millis().checked_sub(start.as_millis())?;
    let unpaused_elapsed = elapsed.saturating_sub(player.total_paused.as_millis());
    Some(unpaused_elapsed.saturating_sub(player.clip.delay.as_millis()))
}

fn delay_is_active(player: &AnimationPlayer, time: AnimationTime) -> bool {
    let Some(start) = player.started_at else {
        return false;
    };
    let elapsed = time
        .as_millis()
        .saturating_sub(start.as_millis())
        .saturating_sub(player.total_paused.as_millis());
    elapsed < player.clip.delay.as_millis()
}

fn delay_wake_intent(player: &AnimationPlayer) -> AnimationScheduleIntent {
    let Some(start) = player.started_at else {
        return AnimationScheduleIntent::NoWork;
    };
    let Some(wake_time) = start
        .checked_add_delay(player.clip.delay)
        .and_then(|time| time.checked_add_delay(player.total_paused))
    else {
        return AnimationScheduleIntent::NoWork;
    };
    AnimationScheduleIntent::WakeAt(wake_time)
}

fn effective_player_duration(player: &AnimationPlayer) -> u64 {
    if player.motion_preference == AnimationMotionPreference::ReducedMotion
        && player.clip.reduced_motion == AnimationReducedMotionPolicy::Shorten
    {
        return (player.clip.duration.as_millis() / 2).max(1);
    }
    player.clip.duration.as_millis()
}

fn completed_iterations_for(active_elapsed: u64, duration: u64, player: &AnimationPlayer) -> u32 {
    let total_iterations = player.clip.playback.iterations();
    if active_elapsed >= duration.saturating_mul(u64::from(total_iterations)) {
        total_iterations
    } else {
        u32::try_from(active_elapsed / duration).unwrap_or(total_iterations)
    }
}

fn append_iteration_events(events: &mut Vec<AnimationLifecycleEvent>, from: u32, to: u32) {
    let crossed = to.saturating_sub(from);
    if crossed == 0 {
        return;
    }
    let individual_limit = PLAYER_EVENT_LIMIT.saturating_sub(1) as u32;
    let individual = crossed.min(individual_limit);
    for index in 1..=individual {
        events.push(AnimationLifecycleEvent::IterationCompleted {
            iteration: from + index,
        });
    }
    if crossed > individual {
        events.push(AnimationLifecycleEvent::IterationsSkipped {
            count: crossed - individual,
        });
    }
}

fn sample_for_active_elapsed(
    player: &AnimationPlayer,
    active_elapsed: u64,
    duration: u64,
) -> AnimationSample {
    let iterations = player.clip.playback.iterations();
    let total_duration = duration.saturating_mul(u64::from(iterations));
    let completed = active_elapsed >= total_duration;
    let iteration = if completed {
        iterations.saturating_sub(1)
    } else {
        u32::try_from(active_elapsed / duration).unwrap_or(iterations.saturating_sub(1))
    };
    let iteration_elapsed = if completed {
        duration
    } else {
        active_elapsed % duration
    };
    let direction = player.clip.playback.direction_for(iteration);
    let linear = normalize_progress_millis(iteration_elapsed, duration);
    let directed = apply_direction(linear, direction);
    let progress = apply_typed_easing(directed, player.clip.easing);
    let effect_family = if player.motion_preference == AnimationMotionPreference::ReducedMotion
        && player.clip.reduced_motion == AnimationReducedMotionPolicy::Simplify
    {
        format!("{}{}", player.clip.effect_family, SIMPLIFIED_SUFFIX)
    } else {
        player.clip.effect_family.clone()
    };
    player_sample(player, progress, iteration, direction, effect_family)
}

fn player_sample(
    player: &AnimationPlayer,
    progress: NormalizedAnimationProgress,
    iteration: u32,
    direction: AnimationDirection,
    effect_family: String,
) -> AnimationSample {
    AnimationSample {
        animation_id: player.clip.animation_id.clone(),
        target_id: player.clip.target_id.clone(),
        effect_family,
        progress,
        iteration,
        direction,
    }
}

fn normalize_progress_millis(elapsed: u64, duration: u64) -> NormalizedAnimationProgress {
    if elapsed >= duration {
        return FULL_PROGRESS;
    }
    let raw = elapsed.saturating_mul(FULL_PROGRESS_U64) / duration;
    let bounded = u32::try_from(raw.min(FULL_PROGRESS_U64)).unwrap_or(FULL_PROGRESS.get());
    NormalizedAnimationProgress::try_new(bounded).unwrap_or(FULL_PROGRESS)
}

fn apply_direction(
    progress: NormalizedAnimationProgress,
    direction: AnimationDirection,
) -> NormalizedAnimationProgress {
    match direction {
        AnimationDirection::Forward | AnimationDirection::PingPong => progress,
        AnimationDirection::Reverse => {
            NormalizedAnimationProgress::try_new(FULL_PROGRESS.get().saturating_sub(progress.get()))
                .unwrap_or(FULL_PROGRESS)
        }
    }
}

fn apply_typed_easing(
    progress: NormalizedAnimationProgress,
    easing: AnimationEasing,
) -> NormalizedAnimationProgress {
    match easing {
        AnimationEasing::Linear => progress,
        AnimationEasing::QuadIn => quadratic_in(progress),
        AnimationEasing::QuadOut => quadratic_out(progress),
    }
}

fn invalid_transition(
    player: &AnimationPlayer,
    message: impl Into<String>,
) -> AnimationPlayerOutcome {
    invalid_player_outcome(
        player,
        AnimationDiagnosticCode::InvalidTransition,
        "phase",
        message,
    )
}

fn invalid_player_outcome(
    player: &AnimationPlayer,
    code: AnimationDiagnosticCode,
    subject: impl Into<String>,
    message: impl Into<String>,
) -> AnimationPlayerOutcome {
    AnimationPlayerOutcome {
        player: player.clone(),
        samples: Vec::new(),
        events: Vec::new(),
        diagnostics: vec![AnimationDiagnostic::new(
            code,
            player.clip.animation_id.as_str(),
            subject,
            message,
        )],
        schedule_intent: AnimationScheduleIntent::NoWork,
    }
}

/// Validates shared animation intents and returns deterministic diagnostics.
#[must_use]
pub fn validate_animation_intents(intents: &[AnimationIntent]) -> AnimationValidationReport {
    let mut diagnostics = Vec::with_capacity(intents.len());
    let mut seen_ids = std::collections::BTreeSet::new();
    for intent in intents {
        if !seen_ids.insert(intent.animation_id.clone()) {
            diagnostics.push(AnimationDiagnostic::new(
                AnimationDiagnosticCode::DuplicateAnimationId,
                intent.animation_id.clone(),
                "animation_id",
                "duplicate animation ID",
            ));
        }
        diagnostics.extend(intent_diagnostics(intent));
    }
    let mut sorted = intents.to_vec();
    sorted.sort_by(|left, right| left.animation_id.cmp(&right.animation_id));
    AnimationValidationReport {
        diagnostics,
        intents: sorted,
    }
}

/// Advances one shared animation from explicit elapsed-time input.
#[must_use]
pub fn advance_animation(
    intent: &AnimationIntent,
    elapsed: Duration,
    reduced_motion_enabled: bool,
) -> AnimationProgress {
    let diagnostics = intent_diagnostics(intent);
    if !diagnostics.is_empty() {
        return AnimationProgress {
            animation_id: intent.animation_id.clone(),
            progress: ZERO_PROGRESS,
            completed: false,
            emitted_effects: Vec::new(),
            diagnostics,
        };
    }

    let strategy = if reduced_motion_enabled {
        intent.reduced_motion.as_str()
    } else {
        REDUCED_FULL_MOTION
    };
    if strategy == REDUCED_NOOP {
        return reduced_noop_progress(intent);
    }
    if strategy == REDUCED_SNAP {
        return reduced_snap_progress(intent);
    }

    let effective_duration = effective_duration(intent.duration, strategy);
    let active_elapsed = elapsed.checked_sub(intent.delay).unwrap_or(Duration::ZERO);
    let linear_progress = normalize_progress(active_elapsed, effective_duration);
    let eased_progress = apply_easing(linear_progress, intent.easing.as_str());
    // Completion belongs to the timeline: easing can reach full progress early (quad-out does
    // for the last fraction of a percent) without extending or shortening the animation.
    let completed = linear_progress >= FULL_PROGRESS;
    let family = projected_family(intent.effect_family.as_str(), strategy);
    AnimationProgress {
        animation_id: intent.animation_id.clone(),
        progress: eased_progress,
        completed,
        emitted_effects: vec![AnimationEffectRequest {
            animation_id: intent.animation_id.clone(),
            effect_family: family,
            target_scope: intent.target_scope.clone(),
            progress: eased_progress,
        }],
        diagnostics: Vec::new(),
    }
}

/// Advances an animation from a compatibility elapsed-millisecond value.
#[must_use]
pub fn advance_animation_ms(
    intent: &AnimationIntent,
    elapsed_ms: u32,
    reduced_motion_enabled: bool,
) -> AnimationProgress {
    advance_animation(
        intent,
        Duration::from_millis(u64::from(elapsed_ms)),
        reduced_motion_enabled,
    )
}

/// Projects shared animation requests into a renderer-owned adapter contract.
#[must_use]
pub fn project_animation(
    progress: &AnimationProgress,
    adapter: AnimationRendererAdapter,
) -> RendererAnimationProjection {
    let mut projection = RendererAnimationProjection {
        renderer: adapter.label().to_string(),
        requests: Vec::with_capacity(progress.emitted_effects.len()),
        diagnostics: Vec::with_capacity(PROJECTION_ISSUE_BOUND),
    };
    if adapter == AnimationRendererAdapter::Missing {
        projection.diagnostics.push(AnimationDiagnostic::new(
            AnimationDiagnosticCode::MissingAdapterSupport,
            progress.animation_id.clone(),
            adapter.label(),
            "animation renderer adapter is unavailable",
        ));
        return projection;
    }
    projection
        .diagnostics
        .extend(progress.diagnostics.iter().cloned());
    for request in &progress.emitted_effects {
        match implementation_for(adapter, request.effect_family.as_str()) {
            Some(implementation) => projection.requests.push(RendererAnimationRequest {
                animation_id: request.animation_id.clone(),
                renderer: adapter.label().to_string(),
                implementation,
                target_scope: request.target_scope.clone(),
                progress: request.progress,
            }),
            None => projection.diagnostics.push(AnimationDiagnostic::new(
                AnimationDiagnosticCode::MissingAdapterSupport,
                request.animation_id.clone(),
                adapter.label(),
                format!(
                    "renderer adapter `{}` does not support `{}`",
                    adapter.label(),
                    request.effect_family
                ),
            )),
        }
    }
    projection
}

/// Builds deterministic projection evidence and hashes it with BLAKE3.
#[must_use]
pub fn animation_projection_evidence(
    fixture_id: impl Into<String>,
    projection: &RendererAnimationProjection,
    artifact_path: impl Into<String>,
    divergence_reason: impl Into<String>,
) -> AnimationProjectionEvidence {
    let fixture_id = fixture_id.into();
    let artifact_path = artifact_path.into();
    let divergence_reason = divergence_reason.into();
    let shared_state_material = shared_state_material(projection);
    let snapshot_material = snapshot_material(projection, &artifact_path, &divergence_reason);
    let artifact_material = format!(
        "{}{HASH_SEPARATOR}{}{HASH_SEPARATOR}{}",
        projection.renderer, artifact_path, snapshot_material
    );
    AnimationProjectionEvidence {
        fixture_id,
        renderer: projection.renderer.clone(),
        shared_state_hash: blake3_hash(&shared_state_material),
        logical_snapshot_hash: blake3_hash(&snapshot_material),
        artifact_path,
        artifact_hash: blake3_hash(&artifact_material),
        diagnostics: projection
            .diagnostics
            .iter()
            .map(|diagnostic| format!("{:?}:{}", diagnostic.code, diagnostic.subject))
            .collect(),
        divergence_reason,
    }
}

fn intent_diagnostics(intent: &AnimationIntent) -> Vec<AnimationDiagnostic> {
    let mut diagnostics = Vec::with_capacity(INTENT_ISSUE_BOUND);
    if intent.animation_id.trim().is_empty()
        || intent.effect_family.trim().is_empty()
        || intent.target_scope.trim().is_empty()
    {
        diagnostics.push(AnimationDiagnostic::new(
            AnimationDiagnosticCode::MissingRequiredField,
            intent.animation_id.clone(),
            "intent",
            "animation ID, effect family, and target scope are required",
        ));
    }
    if intent.duration.is_zero() {
        diagnostics.push(AnimationDiagnostic::new(
            AnimationDiagnosticCode::InvalidTiming,
            intent.animation_id.clone(),
            "duration",
            "duration must be greater than zero",
        ));
    }
    if !KNOWN_EFFECTS.contains(&intent.effect_family.as_str()) {
        diagnostics.push(AnimationDiagnostic::new(
            AnimationDiagnosticCode::UnsupportedEffectFamily,
            intent.animation_id.clone(),
            "effect_family",
            format!(
                "unsupported animation effect family `{}`",
                intent.effect_family
            ),
        ));
    }
    if !KNOWN_EASINGS.contains(&intent.easing.as_str()) {
        diagnostics.push(AnimationDiagnostic::new(
            AnimationDiagnosticCode::UnknownEasing,
            intent.animation_id.clone(),
            "easing",
            format!("unknown animation easing `{}`", intent.easing),
        ));
    }
    if !KNOWN_PLAYBACK_POLICIES.contains(&intent.playback_policy.as_str()) {
        diagnostics.push(AnimationDiagnostic::new(
            AnimationDiagnosticCode::UnsupportedPlaybackPolicy,
            intent.animation_id.clone(),
            "playback_policy",
            format!(
                "unsupported animation playback policy `{}`",
                intent.playback_policy
            ),
        ));
    }
    if !KNOWN_REDUCED_MOTION.contains(&intent.reduced_motion.as_str()) {
        diagnostics.push(AnimationDiagnostic::new(
            AnimationDiagnosticCode::UnsupportedPlaybackPolicy,
            intent.animation_id.clone(),
            "reduced_motion",
            format!(
                "unsupported reduced-motion strategy `{}`",
                intent.reduced_motion
            ),
        ));
    }
    diagnostics
}

fn reduced_noop_progress(intent: &AnimationIntent) -> AnimationProgress {
    AnimationProgress {
        animation_id: intent.animation_id.clone(),
        progress: FULL_PROGRESS,
        completed: true,
        emitted_effects: Vec::with_capacity(EMPTY_ISSUE_BOUND),
        diagnostics: vec![AnimationDiagnostic::new(
            AnimationDiagnosticCode::ReducedMotionNoop,
            intent.animation_id.clone(),
            NOOP_DIAGNOSTIC_SUBJECT,
            "reduced motion produced a deterministic no-op",
        )],
    }
}

fn reduced_snap_progress(intent: &AnimationIntent) -> AnimationProgress {
    AnimationProgress {
        animation_id: intent.animation_id.clone(),
        progress: FULL_PROGRESS,
        completed: true,
        emitted_effects: vec![AnimationEffectRequest {
            animation_id: intent.animation_id.clone(),
            effect_family: SNAP_FAMILY.to_string(),
            target_scope: intent.target_scope.clone(),
            progress: FULL_PROGRESS,
        }],
        diagnostics: Vec::with_capacity(SINGLE_ISSUE_BOUND),
    }
}

fn effective_duration(duration: Duration, strategy: &str) -> Duration {
    if strategy == REDUCED_SHORTEN {
        return duration
            .checked_div(REDUCED_MOTION_SHORTEN_DIVISOR)
            .filter(|shortened| !shortened.is_zero())
            .unwrap_or(duration);
    }
    duration
}

fn projected_family(effect_family: &str, strategy: &str) -> String {
    if strategy == REDUCED_SIMPLIFY {
        return format!("{effect_family}{SIMPLIFIED_SUFFIX}");
    }
    effect_family.to_string()
}

fn normalize_progress(active_elapsed: Duration, duration: Duration) -> NormalizedAnimationProgress {
    if active_elapsed >= duration {
        return FULL_PROGRESS;
    }
    let numerator = active_elapsed
        .as_nanos()
        .saturating_mul(u128::from(FULL_PROGRESS.get()));
    let raw = numerator / duration.as_nanos();
    let bounded =
        u32::try_from(raw.min(u128::from(FULL_PROGRESS.get()))).unwrap_or(FULL_PROGRESS.get());
    NormalizedAnimationProgress::try_new(bounded).unwrap_or(FULL_PROGRESS)
}

fn apply_easing(
    progress: NormalizedAnimationProgress,
    easing: &str,
) -> NormalizedAnimationProgress {
    match easing {
        EASING_LINEAR => progress,
        EASING_QUAD_IN => quadratic_in(progress),
        EASING_QUAD_OUT => quadratic_out(progress),
        _ => progress,
    }
}

fn quadratic_in(progress: NormalizedAnimationProgress) -> NormalizedAnimationProgress {
    let scalar = u64::from(progress.get());
    let squared = scalar * scalar / FULL_PROGRESS_U64;
    let bounded = u32::try_from(squared.min(FULL_PROGRESS_U64)).unwrap_or(FULL_PROGRESS.get());
    NormalizedAnimationProgress::try_new(bounded).unwrap_or(FULL_PROGRESS)
}

fn quadratic_out(progress: NormalizedAnimationProgress) -> NormalizedAnimationProgress {
    let inverse = FULL_PROGRESS.get().saturating_sub(progress.get());
    let eased_inverse = quadratic_in(
        NormalizedAnimationProgress::try_new(inverse).unwrap_or(NormalizedAnimationProgress::ZERO),
    );
    NormalizedAnimationProgress::try_new(FULL_PROGRESS.get().saturating_sub(eased_inverse.get()))
        .unwrap_or(FULL_PROGRESS)
}

fn implementation_for(adapter: AnimationRendererAdapter, effect_family: &str) -> Option<String> {
    match adapter {
        AnimationRendererAdapter::SubwayratTachyonFx => {
            subwayrat_tachyonfx_implementation(effect_family)
        }
        AnimationRendererAdapter::MeteoriteCss => meteorite_css_implementation(effect_family),
        AnimationRendererAdapter::Missing => None,
    }
}

fn subwayrat_tachyonfx_implementation(effect_family: &str) -> Option<String> {
    match effect_family {
        EFFECT_FADE => Some("tachyonfx::fx::fade".to_string()),
        EFFECT_HIGHLIGHT => Some("tachyonfx::fx::highlight".to_string()),
        SNAP_FAMILY => Some("tachyonfx::snap".to_string()),
        family if family.ends_with(SIMPLIFIED_SUFFIX) => {
            Some("tachyonfx::reduced-motion".to_string())
        }
        _ => None,
    }
}

fn meteorite_css_implementation(effect_family: &str) -> Option<String> {
    match effect_family {
        EFFECT_FADE => Some("css:opacity-transition".to_string()),
        EFFECT_HIGHLIGHT => Some("css:highlight-token".to_string()),
        EFFECT_SLIDE => Some("css:transform-transition".to_string()),
        SNAP_FAMILY => Some("css:reduced-motion-snap".to_string()),
        family if family.ends_with(SIMPLIFIED_SUFFIX) => {
            Some("css:reduced-motion-simple".to_string())
        }
        _ => None,
    }
}

fn shared_state_material(projection: &RendererAnimationProjection) -> String {
    let mut material = String::new();
    for request in &projection.requests {
        material.push_str(&format!(
            "{}{}{}{}{}{}{}\n",
            request.animation_id,
            HASH_SEPARATOR,
            request.target_scope,
            HASH_SEPARATOR,
            request.progress,
            HASH_SEPARATOR,
            request.implementation
        ));
    }
    for diagnostic in &projection.diagnostics {
        material.push_str(&format!(
            "{:?}{}{}{}{}\n",
            diagnostic.code,
            HASH_SEPARATOR,
            diagnostic.animation_id,
            HASH_SEPARATOR,
            diagnostic.subject
        ));
    }
    material
}

fn snapshot_material(
    projection: &RendererAnimationProjection,
    artifact_path: &str,
    divergence_reason: &str,
) -> String {
    format!(
        "{}{}{}{}{}{}{}",
        projection.renderer,
        HASH_SEPARATOR,
        artifact_path,
        HASH_SEPARATOR,
        divergence_reason,
        HASH_SEPARATOR,
        shared_state_material(projection)
    )
}

fn blake3_hash(material: &str) -> String {
    blake3::hash(material.as_bytes()).to_hex().to_string()
}

#[path = "animation/composition.rs"]
mod composition;
pub use composition::*;

#[path = "animation/runtime_adapter.rs"]
mod runtime_adapter;
pub use runtime_adapter::*;

#[cfg(test)]
#[path = "animation/tests.rs"]
mod tests;
