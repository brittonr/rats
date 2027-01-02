//! Native Iced render-smoke receipt schema and validation.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::TargetFamily;

/// Checked native smoke receipt schema.
pub const NATIVE_SMOKE_SCHEMA: &str = "iced.native-smoke.v1";
/// Checked native smoke fixture set.
pub const NATIVE_SMOKE_FIXTURES: &[&str] = &[
    "theme.tokens",
    "chrome.shell",
    "workspace-shell.positive",
    "workspace-shell.negative",
];
const FAILURE_STAGES: &[&str] = &[
    "display-preflight",
    "graphics-adapter",
    "font-load",
    "timeout",
    "unsupported-platform",
    "backend-initialization",
    "render-initialization",
    "initial-render",
    "interaction",
    "post-interaction-render",
    "close-before-complete",
];

/// Seconds the native smoke waits for the whole bounded sequence before it reports the stage
/// that never completed. The wrapper scripts and the workflow jobs enforce a longer outer
/// limit, so a stalled run writes a named-stage receipt before anything kills it.
pub const SMOKE_DEADLINE_SECONDS: u64 = 30;

/// Native render-smoke status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NativeSmokeStatus {
    /// Window/backend/render/interaction sequence passed.
    Pass,
    /// One classified native stage failed.
    Fail,
}

/// Per-stage outcome payload of a native Iced smoke receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeSmokeOutcome {
    /// Complete bounded smoke pass with all three render/interaction stages recorded.
    Passed {
        /// Reached stage (expected `"post-interaction-render"`).
        stage: String,
        /// Deterministic exit classification (expected `"bounded-smoke-complete"`).
        exit_reason: String,
        /// Whether initial native redraw evidence was observed.
        initial_render: bool,
        /// Whether the shared transition accepted the interaction.
        interaction_accepted: bool,
        /// Whether a redraw was observed after accepted interaction state.
        post_interaction_render: bool,
        /// Unexpected diagnostic decoded from external JSON (rejected by validation).
        diagnostic: Option<String>,
    },
    /// Failed before the initial render completed.
    FailedBeforeRender {
        /// Failing stage label.
        stage: String,
        /// Deterministic exit classification.
        exit_reason: String,
        /// Classified runtime diagnostic.
        diagnostic: Option<String>,
    },
    /// Failed after the initial render completed, before interaction acceptance.
    FailedAfterInitialRender {
        /// Failing stage label.
        stage: String,
        /// Deterministic exit classification.
        exit_reason: String,
        /// Classified runtime diagnostic.
        diagnostic: Option<String>,
    },
    /// Failed after interaction acceptance, before post-interaction render completed.
    FailedAfterInteraction {
        /// Failing stage label.
        stage: String,
        /// Deterministic exit classification.
        exit_reason: String,
        /// Classified runtime diagnostic.
        diagnostic: Option<String>,
    },
    /// Contradictory failure combination decoded from external JSON.
    FailedContradictory {
        /// Failing stage label.
        stage: String,
        /// Deterministic exit classification.
        exit_reason: String,
        /// Decoded initial-render flag.
        initial_render: bool,
        /// Decoded interaction-accepted flag.
        interaction_accepted: bool,
        /// Decoded post-interaction-render flag.
        post_interaction_render: bool,
        /// Classified runtime diagnostic.
        diagnostic: Option<String>,
    },
}

impl NativeSmokeOutcome {
    /// Pass or fail status derived from the stage variant.
    #[must_use]
    pub const fn status(&self) -> NativeSmokeStatus {
        match self {
            Self::Passed { .. } => NativeSmokeStatus::Pass,
            Self::FailedBeforeRender { .. }
            | Self::FailedAfterInitialRender { .. }
            | Self::FailedAfterInteraction { .. }
            | Self::FailedContradictory { .. } => NativeSmokeStatus::Fail,
        }
    }

    /// Last reached or failed stage label.
    #[must_use]
    pub fn stage(&self) -> &str {
        match self {
            Self::Passed { stage, .. }
            | Self::FailedBeforeRender { stage, .. }
            | Self::FailedAfterInitialRender { stage, .. }
            | Self::FailedAfterInteraction { stage, .. }
            | Self::FailedContradictory { stage, .. } => stage,
        }
    }

    /// Deterministic exit classification.
    #[must_use]
    pub fn exit_reason(&self) -> &str {
        match self {
            Self::Passed { exit_reason, .. }
            | Self::FailedBeforeRender { exit_reason, .. }
            | Self::FailedAfterInitialRender { exit_reason, .. }
            | Self::FailedAfterInteraction { exit_reason, .. }
            | Self::FailedContradictory { exit_reason, .. } => exit_reason,
        }
    }

    /// Runtime diagnostic, when present.
    #[must_use]
    pub fn diagnostic(&self) -> Option<&str> {
        match self {
            Self::Passed { diagnostic, .. }
            | Self::FailedBeforeRender { diagnostic, .. }
            | Self::FailedAfterInitialRender { diagnostic, .. }
            | Self::FailedAfterInteraction { diagnostic, .. }
            | Self::FailedContradictory { diagnostic, .. } => diagnostic.as_deref(),
        }
    }

    /// Whether initial native redraw evidence was observed.
    #[must_use]
    pub const fn initial_render(&self) -> bool {
        match self {
            Self::Passed { initial_render, .. }
            | Self::FailedContradictory { initial_render, .. } => *initial_render,
            Self::FailedBeforeRender { .. } => false,
            Self::FailedAfterInitialRender { .. } | Self::FailedAfterInteraction { .. } => true,
        }
    }

    /// Whether the shared transition accepted the interaction.
    #[must_use]
    pub const fn interaction_accepted(&self) -> bool {
        match self {
            Self::Passed {
                interaction_accepted,
                ..
            }
            | Self::FailedContradictory {
                interaction_accepted,
                ..
            } => *interaction_accepted,
            Self::FailedBeforeRender { .. } | Self::FailedAfterInitialRender { .. } => false,
            Self::FailedAfterInteraction { .. } => true,
        }
    }

    /// Whether a redraw was observed after accepted interaction state.
    #[must_use]
    pub const fn post_interaction_render(&self) -> bool {
        match self {
            Self::Passed {
                post_interaction_render,
                ..
            }
            | Self::FailedContradictory {
                post_interaction_render,
                ..
            } => *post_interaction_render,
            Self::FailedBeforeRender { .. }
            | Self::FailedAfterInitialRender { .. }
            | Self::FailedAfterInteraction { .. } => false,
        }
    }
}

/// Flat JSON wire representation preserving the exact `iced.native-smoke.v1` schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct NativeSmokeReceiptWire {
    schema: String,
    status: NativeSmokeStatus,
    stage: String,
    target: String,
    iced_version: String,
    backend: String,
    fixture_ids: Vec<String>,
    initial_render: bool,
    interaction: String,
    interaction_accepted: bool,
    post_interaction_render: bool,
    exit_reason: String,
    diagnostic: Option<String>,
}

/// Deterministic native Iced smoke receipt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "NativeSmokeReceiptWire", into = "NativeSmokeReceiptWire")]
pub struct NativeSmokeReceipt {
    /// Receipt schema.
    pub schema: String,
    /// Cargo target triple.
    pub target: String,
    /// Pinned Iced release.
    pub iced_version: String,
    /// Renderer and window path the run took.
    pub backend: String,
    /// Fixed fixture identities mounted by the smoke.
    pub fixture_ids: Vec<String>,
    /// Bounded interaction delivered through the Iced update path.
    pub interaction: String,
    /// Per-stage outcome payload (pass or classified stage failure).
    pub outcome: NativeSmokeOutcome,
}

impl From<NativeSmokeReceiptWire> for NativeSmokeReceipt {
    fn from(wire: NativeSmokeReceiptWire) -> Self {
        let outcome = match wire.status {
            NativeSmokeStatus::Pass => NativeSmokeOutcome::Passed {
                stage: wire.stage,
                exit_reason: wire.exit_reason,
                initial_render: wire.initial_render,
                interaction_accepted: wire.interaction_accepted,
                post_interaction_render: wire.post_interaction_render,
                diagnostic: wire.diagnostic,
            },
            NativeSmokeStatus::Fail => match (
                wire.initial_render,
                wire.interaction_accepted,
                wire.post_interaction_render,
            ) {
                (false, false, false) => NativeSmokeOutcome::FailedBeforeRender {
                    stage: wire.stage,
                    exit_reason: wire.exit_reason,
                    diagnostic: wire.diagnostic,
                },
                (true, false, false) => NativeSmokeOutcome::FailedAfterInitialRender {
                    stage: wire.stage,
                    exit_reason: wire.exit_reason,
                    diagnostic: wire.diagnostic,
                },
                (true, true, false) => NativeSmokeOutcome::FailedAfterInteraction {
                    stage: wire.stage,
                    exit_reason: wire.exit_reason,
                    diagnostic: wire.diagnostic,
                },
                (initial_render, interaction_accepted, post_interaction_render) => {
                    NativeSmokeOutcome::FailedContradictory {
                        stage: wire.stage,
                        exit_reason: wire.exit_reason,
                        initial_render,
                        interaction_accepted,
                        post_interaction_render,
                        diagnostic: wire.diagnostic,
                    }
                }
            },
        };
        Self {
            schema: wire.schema,
            target: wire.target,
            iced_version: wire.iced_version,
            backend: wire.backend,
            fixture_ids: wire.fixture_ids,
            interaction: wire.interaction,
            outcome,
        }
    }
}

impl From<NativeSmokeReceipt> for NativeSmokeReceiptWire {
    fn from(receipt: NativeSmokeReceipt) -> Self {
        let status = receipt.outcome.status();
        let initial_render = receipt.outcome.initial_render();
        let interaction_accepted = receipt.outcome.interaction_accepted();
        let post_interaction_render = receipt.outcome.post_interaction_render();
        let (stage, exit_reason, diagnostic) = match receipt.outcome {
            NativeSmokeOutcome::Passed {
                stage,
                exit_reason,
                diagnostic,
                ..
            }
            | NativeSmokeOutcome::FailedBeforeRender {
                stage,
                exit_reason,
                diagnostic,
            }
            | NativeSmokeOutcome::FailedAfterInitialRender {
                stage,
                exit_reason,
                diagnostic,
            }
            | NativeSmokeOutcome::FailedAfterInteraction {
                stage,
                exit_reason,
                diagnostic,
            }
            | NativeSmokeOutcome::FailedContradictory {
                stage,
                exit_reason,
                diagnostic,
                ..
            } => (stage, exit_reason, diagnostic),
        };
        Self {
            schema: receipt.schema,
            status,
            stage,
            target: receipt.target,
            iced_version: receipt.iced_version,
            backend: receipt.backend,
            fixture_ids: receipt.fixture_ids,
            initial_render,
            interaction: receipt.interaction,
            interaction_accepted,
            post_interaction_render,
            exit_reason,
            diagnostic,
        }
    }
}

impl NativeSmokeReceipt {
    /// Pass or fail status.
    #[must_use]
    pub const fn status(&self) -> NativeSmokeStatus {
        self.outcome.status()
    }

    /// Last reached or failed stage.
    #[must_use]
    pub fn stage(&self) -> &str {
        self.outcome.stage()
    }

    /// Deterministic exit classification.
    #[must_use]
    pub fn exit_reason(&self) -> &str {
        self.outcome.exit_reason()
    }

    /// Classified runtime diagnostic for failures.
    #[must_use]
    pub fn diagnostic(&self) -> Option<&str> {
        self.outcome.diagnostic()
    }

    /// Whether initial native redraw evidence was observed.
    #[must_use]
    pub const fn initial_render(&self) -> bool {
        self.outcome.initial_render()
    }

    /// Whether the shared transition accepted the interaction.
    #[must_use]
    pub const fn interaction_accepted(&self) -> bool {
        self.outcome.interaction_accepted()
    }

    /// Whether a redraw was observed after accepted interaction state.
    #[must_use]
    pub const fn post_interaction_render(&self) -> bool {
        self.outcome.post_interaction_render()
    }

    fn with_outcome(backend: &str, outcome: NativeSmokeOutcome) -> Self {
        Self {
            schema: NATIVE_SMOKE_SCHEMA.to_string(),
            target: crate::TARGET_TRIPLE.to_string(),
            iced_version: crate::ICED_VERSION.to_string(),
            backend: backend.to_string(),
            fixture_ids: NATIVE_SMOKE_FIXTURES
                .iter()
                .map(|fixture| (*fixture).to_string())
                .collect(),
            interaction: "workspace-shell.positive".to_string(),
            outcome,
        }
    }

    /// Builds the accepted native smoke receipt for the window path a run took.
    #[must_use]
    pub fn passed(backend: &str) -> Self {
        Self::with_outcome(
            backend,
            NativeSmokeOutcome::Passed {
                stage: "post-interaction-render".to_string(),
                exit_reason: "bounded-smoke-complete".to_string(),
                initial_render: true,
                interaction_accepted: true,
                post_interaction_render: true,
                diagnostic: None,
            },
        )
    }

    /// Builds a fail-closed stage receipt. `backend` is the window path the run took, or the
    /// compiled-set label when the run ended before any path was chosen.
    #[must_use]
    pub fn failed(backend: &str, stage: impl Into<String>, diagnostic: impl Into<String>) -> Self {
        Self::with_outcome(
            backend,
            NativeSmokeOutcome::FailedBeforeRender {
                stage: stage.into(),
                exit_reason: "native-smoke-failed".to_string(),
                diagnostic: Some(diagnostic.into()),
            },
        )
    }

    /// Builds a fail-closed stage receipt that records how far the run had progressed.
    #[must_use]
    pub fn failed_at(
        backend: &str,
        progress: SmokeProgress,
        stage: impl Into<String>,
        diagnostic: impl Into<String>,
    ) -> Self {
        let stage = stage.into();
        let exit_reason = "native-smoke-failed".to_string();
        let diagnostic = Some(diagnostic.into());
        let outcome = match progress {
            SmokeProgress::Starting => NativeSmokeOutcome::FailedBeforeRender {
                stage,
                exit_reason,
                diagnostic,
            },
            SmokeProgress::InitialRender => NativeSmokeOutcome::FailedAfterInitialRender {
                stage,
                exit_reason,
                diagnostic,
            },
            SmokeProgress::InteractionAccepted => NativeSmokeOutcome::FailedAfterInteraction {
                stage,
                exit_reason,
                diagnostic,
            },
        };
        Self::with_outcome(backend, outcome)
    }

    /// Builds the receipt for a run that did not end within the deadline, naming the stage that
    /// never completed.
    #[must_use]
    pub fn deadline_exceeded(backend: &str, progress: SmokeProgress) -> Self {
        let stage = progress.pending_stage().to_string();
        let exit_reason = "deadline-exceeded".to_string();
        let diagnostic = Some(format!(
            "the {stage} stage did not complete within {SMOKE_DEADLINE_SECONDS} seconds"
        ));
        let outcome = match progress {
            SmokeProgress::Starting => NativeSmokeOutcome::FailedBeforeRender {
                stage,
                exit_reason,
                diagnostic,
            },
            SmokeProgress::InitialRender => NativeSmokeOutcome::FailedAfterInitialRender {
                stage,
                exit_reason,
                diagnostic,
            },
            SmokeProgress::InteractionAccepted => NativeSmokeOutcome::FailedAfterInteraction {
                stage,
                exit_reason,
                diagnostic,
            },
        };
        Self::with_outcome(backend, outcome)
    }
}

/// Stable native receipt diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeSmokeIssueCode {
    /// Receipt schema is unsupported.
    UnsupportedSchema,
    /// Target, Iced release, or window path differs from the pinned configuration.
    EnvironmentMismatch,
    /// Fixed fixture identity or order is stale.
    FixtureMismatch,
    /// Passing receipt lacks render or interaction evidence.
    IncompletePass,
    /// Failure receipt lacks a classified stage or diagnostic.
    UnclassifiedFailure,
    /// Failure stage is outside the bounded native smoke vocabulary.
    UnsupportedFailureStage,
    /// Failure receipt claims progress that its failing stage rules out.
    ContradictoryFailure,
}

/// Deterministic native receipt validation diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeSmokeIssue {
    /// Stable diagnostic code.
    pub code: NativeSmokeIssueCode,
    /// Field subject.
    pub subject: String,
    /// Human-readable explanation.
    pub message: String,
}

/// Validates native receipt structure while preserving pass/fail status as
/// evidence rather than silently converting failure into success.
#[must_use]
pub fn validate_native_smoke_receipt(receipt: &NativeSmokeReceipt) -> Vec<NativeSmokeIssue> {
    let mut issues = Vec::new();
    if receipt.schema != NATIVE_SMOKE_SCHEMA {
        issues.push(smoke_issue(
            NativeSmokeIssueCode::UnsupportedSchema,
            "schema",
            "native Iced smoke receipt schema is unsupported",
        ));
    }
    if receipt.target != crate::TARGET_TRIPLE
        || receipt.iced_version != crate::ICED_VERSION
        || !backend_matches(receipt)
    {
        issues.push(smoke_issue(
            NativeSmokeIssueCode::EnvironmentMismatch,
            "environment",
            "native Iced target, version, or window path does not match the pinned configuration",
        ));
    }
    let expected = NATIVE_SMOKE_FIXTURES
        .iter()
        .map(|fixture| (*fixture).to_string())
        .collect::<Vec<_>>();
    if receipt.fixture_ids != expected {
        issues.push(smoke_issue(
            NativeSmokeIssueCode::FixtureMismatch,
            "fixture_ids",
            "native Iced smoke fixture set is stale or reordered",
        ));
    }
    match &receipt.outcome {
        NativeSmokeOutcome::Passed {
            stage,
            exit_reason,
            initial_render,
            interaction_accepted,
            post_interaction_render,
            diagnostic,
        } if !*initial_render
            || !*interaction_accepted
            || !*post_interaction_render
            || stage != "post-interaction-render"
            || exit_reason != "bounded-smoke-complete"
            || diagnostic.is_some() =>
        {
            issues.push(smoke_issue(
                NativeSmokeIssueCode::IncompletePass,
                "status",
                "passing native receipt requires initial and post-interaction render evidence",
            ));
        }
        NativeSmokeOutcome::FailedBeforeRender {
            stage, diagnostic, ..
        }
        | NativeSmokeOutcome::FailedAfterInitialRender {
            stage, diagnostic, ..
        }
        | NativeSmokeOutcome::FailedAfterInteraction {
            stage, diagnostic, ..
        }
        | NativeSmokeOutcome::FailedContradictory {
            stage, diagnostic, ..
        } if stage.trim().is_empty()
            || diagnostic.as_deref().unwrap_or_default().trim().is_empty() =>
        {
            issues.push(smoke_issue(
                NativeSmokeIssueCode::UnclassifiedFailure,
                "diagnostic",
                "failed native receipt requires a stage and diagnostic",
            ));
        }
        _ => {}
    }
    if receipt.status() == NativeSmokeStatus::Fail && !FAILURE_STAGES.contains(&receipt.stage()) {
        issues.push(smoke_issue(
            NativeSmokeIssueCode::UnsupportedFailureStage,
            "stage",
            "failed native receipt stage is outside the bounded vocabulary",
        ));
    }
    if receipt.status() == NativeSmokeStatus::Fail && failure_flags_contradict_stage(receipt) {
        issues.push(smoke_issue(
            NativeSmokeIssueCode::ContradictoryFailure,
            "stage",
            "failed native receipt claims progress its failing stage rules out",
        ));
    }
    issues
}

/// A pass names the window path it ran on. A failure may instead carry the compiled-set label
/// when it ended before any path was chosen.
fn backend_matches(receipt: &NativeSmokeReceipt) -> bool {
    let family = TargetFamily::of(crate::TARGET_TRIPLE);
    let path = family
        .runtime_backends()
        .contains(&receipt.backend.as_str());
    match receipt.status() {
        NativeSmokeStatus::Pass => path,
        NativeSmokeStatus::Fail => path || receipt.backend == family.compiled_backend(),
    }
}

/// A failed run never claims the final render, and a stage can only be reached after the
/// stages before it, so the progress flags must agree with the stage that failed.
fn failure_flags_contradict_stage(receipt: &NativeSmokeReceipt) -> bool {
    match &receipt.outcome {
        NativeSmokeOutcome::Passed { .. } => false,
        NativeSmokeOutcome::FailedContradictory { .. } => true,
        NativeSmokeOutcome::FailedBeforeRender { stage, .. } => {
            matches!(stage.as_str(), "interaction" | "post-interaction-render")
        }
        NativeSmokeOutcome::FailedAfterInitialRender { stage, .. } => {
            !matches!(
                stage.as_str(),
                "interaction" | "timeout" | "close-before-complete"
            )
        }
        NativeSmokeOutcome::FailedAfterInteraction { stage, .. } => {
            !matches!(
                stage.as_str(),
                "post-interaction-render" | "timeout" | "close-before-complete"
            )
        }
    }
}

/// How far one native smoke run has progressed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SmokeProgress {
    /// No frame has been drawn yet.
    #[default]
    Starting,
    /// A frame was drawn and the bounded interaction has not been accepted.
    InitialRender,
    /// The shared transition accepted the interaction; the next frame completes the run.
    InteractionAccepted,
}

impl SmokeProgress {
    /// Stage that has not completed while the run is in this state.
    #[must_use]
    pub const fn pending_stage(self) -> &'static str {
        match self {
            Self::Starting => "initial-render",
            Self::InitialRender => "interaction",
            Self::InteractionAccepted => "post-interaction-render",
        }
    }
}

/// One observation from the native shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmokeEvent {
    /// The window drew a frame.
    Frame,
    /// The shared transition accepted the bounded interaction.
    InteractionAccepted,
    /// The shared transition rejected the bounded interaction.
    InteractionRejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SmokeRunState {
    Running(SmokeProgress),
    Ended(SmokeProgress),
}

/// Pure state of one native smoke run: the window path it took, how far it has progressed, and
/// whether it has ended.
///
/// Each method returns the receipt that ends the run the first time one is reached and `None`
/// afterwards, so a recorded pass is never overwritten by a later close or deadline and a
/// recorded failure is never upgraded by a later frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmokeRun {
    backend: &'static str,
    state: SmokeRunState,
}

impl SmokeRun {
    /// Starts a run that took the given window path.
    #[must_use]
    pub const fn new(backend: &'static str) -> Self {
        Self {
            backend,
            state: SmokeRunState::Running(SmokeProgress::Starting),
        }
    }

    /// Returns how far the run has progressed.
    #[must_use]
    pub const fn progress(&self) -> SmokeProgress {
        match self.state {
            SmokeRunState::Running(progress) | SmokeRunState::Ended(progress) => progress,
        }
    }

    /// Applies one observation from the native shell.
    #[must_use = "the receipt that ends the run must be recorded"]
    pub fn observe(&mut self, event: SmokeEvent) -> Option<NativeSmokeReceipt> {
        let SmokeRunState::Running(progress) = self.state else {
            return None;
        };
        match (progress, event) {
            (SmokeProgress::Starting, SmokeEvent::Frame) => {
                self.state = SmokeRunState::Running(SmokeProgress::InitialRender);
                None
            }
            (SmokeProgress::InitialRender, SmokeEvent::InteractionAccepted) => {
                self.state = SmokeRunState::Running(SmokeProgress::InteractionAccepted);
                None
            }
            (SmokeProgress::InitialRender, SmokeEvent::InteractionRejected) => self.end(
                progress,
                NativeSmokeReceipt::failed_at(
                    self.backend,
                    progress,
                    "interaction",
                    "the shared transition rejected the bounded interaction",
                ),
            ),
            (SmokeProgress::InteractionAccepted, SmokeEvent::Frame) => {
                self.end(progress, NativeSmokeReceipt::passed(self.backend))
            }
            _ => None,
        }
    }

    /// Reports that the deadline passed before the run ended.
    #[must_use = "the receipt that ends the run must be recorded"]
    pub fn deadline_elapsed(&mut self) -> Option<NativeSmokeReceipt> {
        let SmokeRunState::Running(progress) = self.state else {
            return None;
        };
        self.end(
            progress,
            NativeSmokeReceipt::deadline_exceeded(self.backend, progress),
        )
    }

    /// Reports that the window was closed before the run ended.
    #[must_use = "the receipt that ends the run must be recorded"]
    pub fn close_requested(&mut self) -> Option<NativeSmokeReceipt> {
        let SmokeRunState::Running(progress) = self.state else {
            return None;
        };
        self.end(
            progress,
            NativeSmokeReceipt::failed_at(
                self.backend,
                progress,
                "close-before-complete",
                "native close arrived before bounded smoke completion",
            ),
        )
    }

    fn end(
        &mut self,
        progress: SmokeProgress,
        receipt: NativeSmokeReceipt,
    ) -> Option<NativeSmokeReceipt> {
        self.state = SmokeRunState::Ended(progress);
        Some(receipt)
    }
}

/// Display sockets a session offers. `winit` counts a variable only when it is non-empty.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DisplaySession {
    /// `WAYLAND_DISPLAY` or `WAYLAND_SOCKET` is set and non-empty.
    pub wayland: bool,
    /// `DISPLAY` is set and non-empty.
    pub x11: bool,
}

impl DisplaySession {
    /// Reads the session the way `winit` 0.30 does. `is_set` reports whether a variable is set
    /// and non-empty. A pre-connected `WAYLAND_SOCKET` selects Wayland just as `WAYLAND_DISPLAY`
    /// does, so a run that inherited one must not be recorded as X11.
    #[must_use]
    pub fn from_variables(is_set: impl Fn(&str) -> bool) -> Self {
        Self {
            wayland: is_set("WAYLAND_DISPLAY") || is_set("WAYLAND_SOCKET"),
            x11: is_set("DISPLAY"),
        }
    }
}

/// Failure stage and diagnostic for a smoke that cannot start.
pub type PreflightFailure = (&'static str, &'static str);

/// Window path a native run takes on one target in one session, or why none can start.
///
/// With both Linux backends compiled, `winit` takes Wayland whenever `WAYLAND_DISPLAY` or
/// `WAYLAND_SOCKET` is set and otherwise X11 when `DISPLAY` is set, so the smoke records the
/// path the environment selects instead of assuming one. Windows and macOS need no display
/// variable.
///
/// # Errors
///
/// Returns the failure stage and diagnostic when no path can start.
pub fn windowing_backend(
    target_triple: &str,
    session: DisplaySession,
) -> Result<&'static str, PreflightFailure> {
    match TargetFamily::of(target_triple) {
        TargetFamily::Linux if session.wayland => Ok(crate::BACKEND_WAYLAND),
        TargetFamily::Linux if session.x11 => Ok(crate::BACKEND_X11),
        TargetFamily::Linux => Err((
            "display-preflight",
            "none of WAYLAND_DISPLAY, WAYLAND_SOCKET, or DISPLAY was supplied",
        )),
        TargetFamily::Windows => Ok(crate::BACKEND_WIN32),
        TargetFamily::Apple => Ok(crate::BACKEND_APPKIT),
        TargetFamily::Other => Err((
            "unsupported-platform",
            "the audited Iced feature set has no window backend for this target",
        )),
    }
}

/// Runs one native smoke attempt and turns a panic from the windowing backend into an ordinary
/// failure, so the attempt still ends in a named-stage receipt. `winit` panics, rather than
/// returning an error, when it cannot create its event loop, for example when the display
/// server is unreachable or a runtime library cannot be opened.
///
/// # Errors
///
/// Returns the attempt's own error, or a startup failure when it panicked.
pub fn contain_backend_panic<T>(attempt: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(attempt))
        .unwrap_or_else(|_| Err("the native backend panicked while starting".to_string()))
}

/// Writes one canonical JSON receipt.
///
/// # Errors
///
/// Returns filesystem or JSON serialization failures.
pub fn write_native_smoke_receipt(
    path: impl AsRef<Path>,
    receipt: &NativeSmokeReceipt,
) -> Result<(), String> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let bytes = serde_json::to_vec_pretty(receipt).map_err(|error| error.to_string())?;
    let mut content = bytes;
    content.push(b'\n');
    std::fs::write(path, content).map_err(|error| error.to_string())
}

/// Reads and parses one JSON receipt.
///
/// # Errors
///
/// Returns filesystem or JSON decoding failures.
pub fn read_native_smoke_receipt(path: impl AsRef<Path>) -> Result<NativeSmokeReceipt, String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}

fn smoke_issue(
    code: NativeSmokeIssueCode,
    subject: impl Into<String>,
    message: impl Into<String>,
) -> NativeSmokeIssue {
    NativeSmokeIssue {
        code,
        subject: subject.into(),
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first window path a native run takes on the host these tests run on.
    fn host_backend() -> &'static str {
        TargetFamily::of(crate::TARGET_TRIPLE).runtime_backends()[0]
    }

    fn passed() -> NativeSmokeReceipt {
        NativeSmokeReceipt::passed(host_backend())
    }

    fn failed(stage: &str, diagnostic: &str) -> NativeSmokeReceipt {
        NativeSmokeReceipt::failed(host_backend(), stage, diagnostic)
    }

    #[test]
    fn successful_and_classified_failure_receipts_validate_without_conflation() {
        let passed = passed();
        assert!(validate_native_smoke_receipt(&passed).is_empty());
        for stage in [
            "display-preflight",
            "graphics-adapter",
            "font-load",
            "timeout",
            "unsupported-platform",
            "backend-initialization",
            "render-initialization",
        ] {
            let failed = failed(stage, &format!("{stage} failed"));
            assert!(
                validate_native_smoke_receipt(&failed).is_empty(),
                "stage={stage}"
            );
            assert_eq!(failed.status(), NativeSmokeStatus::Fail);
        }
    }

    #[test]
    fn stale_environment_fixture_and_incomplete_pass_fail_closed() {
        let mut receipt = passed();
        receipt.backend = "wgpu".to_string();
        receipt.fixture_ids.pop();
        if let NativeSmokeOutcome::Passed {
            post_interaction_render,
            ..
        } = &mut receipt.outcome
        {
            *post_interaction_render = false;
        }
        let issues = validate_native_smoke_receipt(&receipt);
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == NativeSmokeIssueCode::EnvironmentMismatch)
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == NativeSmokeIssueCode::FixtureMismatch)
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == NativeSmokeIssueCode::IncompletePass)
        );

        let unknown = failed("unknown-stage", "failed");
        assert!(
            validate_native_smoke_receipt(&unknown)
                .iter()
                .any(|issue| { issue.code == NativeSmokeIssueCode::UnsupportedFailureStage })
        );
    }

    #[test]
    fn a_pass_must_name_a_window_path_while_a_failure_may_carry_the_compiled_label() {
        let mismatch = |receipt: &NativeSmokeReceipt| {
            validate_native_smoke_receipt(receipt)
                .iter()
                .any(|issue| issue.code == NativeSmokeIssueCode::EnvironmentMismatch)
        };
        let compiled = TargetFamily::of(crate::TARGET_TRIPLE).compiled_backend();
        for path in TargetFamily::of(crate::TARGET_TRIPLE).runtime_backends() {
            assert!(!mismatch(&NativeSmokeReceipt::passed(path)), "{path}");
        }
        assert!(!mismatch(&NativeSmokeReceipt::failed(
            compiled,
            "display-preflight",
            "no display"
        )));
        assert!(
            mismatch(&NativeSmokeReceipt::failed(
                "tiny-skia+wgpu+winit",
                "display-preflight",
                "no display"
            )),
            "a failure still has to name a backend this target can have"
        );
        if TargetFamily::of(crate::TARGET_TRIPLE) == TargetFamily::Linux {
            assert!(
                mismatch(&NativeSmokeReceipt::passed(compiled)),
                "a pass on Linux names the X11 or Wayland path, not the compiled set"
            );
        }
    }

    fn run_after(events: &[SmokeEvent]) -> SmokeRun {
        let mut run = SmokeRun::new(host_backend());
        for event in events {
            assert!(
                run.observe(*event).is_none(),
                "setup events must not end the run: {event:?}"
            );
        }
        run
    }

    const FRAME: SmokeEvent = SmokeEvent::Frame;
    const ACCEPTED: SmokeEvent = SmokeEvent::InteractionAccepted;

    #[test]
    fn a_stalled_run_names_the_stage_that_never_completed_and_the_progress_it_reached() {
        for (setup, stage, initial_render, interaction_accepted) in [
            (vec![], "initial-render", false, false),
            (vec![FRAME], "interaction", true, false),
            (vec![FRAME, ACCEPTED], "post-interaction-render", true, true),
        ] {
            let receipt = run_after(&setup)
                .deadline_elapsed()
                .expect("a stalled run ends at the deadline");
            assert_eq!(receipt.status(), NativeSmokeStatus::Fail, "{stage}");
            assert_eq!(receipt.stage(), stage);
            assert_eq!(receipt.exit_reason(), "deadline-exceeded", "{stage}");
            assert_eq!(receipt.initial_render(), initial_render, "{stage}");
            assert_eq!(
                receipt.interaction_accepted(),
                interaction_accepted,
                "{stage}"
            );
            assert!(!receipt.post_interaction_render(), "{stage}");
            let diagnostic = receipt.diagnostic().expect("a diagnostic");
            assert!(
                diagnostic.contains(stage)
                    && diagnostic.contains(&SMOKE_DEADLINE_SECONDS.to_string()),
                "{diagnostic}"
            );
            assert!(
                validate_native_smoke_receipt(&receipt).is_empty(),
                "{stage}: {:?}",
                validate_native_smoke_receipt(&receipt)
            );
            assert_ne!(receipt, passed(), "{stage}");
        }
    }

    #[test]
    fn a_rejected_interaction_fails_at_the_interaction_stage_without_waiting_for_the_deadline() {
        let mut run = run_after(&[FRAME]);
        let receipt = run
            .observe(SmokeEvent::InteractionRejected)
            .expect("a rejection ends the run");
        assert_eq!(receipt.stage(), "interaction");
        assert_eq!(receipt.status(), NativeSmokeStatus::Fail);
        assert_eq!(receipt.exit_reason(), "native-smoke-failed");
        assert!(receipt.initial_render() && !receipt.interaction_accepted());
        assert!(validate_native_smoke_receipt(&receipt).is_empty());
        assert!(
            run.observe(FRAME).is_none(),
            "a later frame cannot upgrade a recorded failure"
        );
    }

    #[test]
    fn closing_early_names_the_close_stage_and_keeps_the_progress_reached() {
        for (setup, initial_render, interaction_accepted) in [
            (vec![], false, false),
            (vec![FRAME], true, false),
            (vec![FRAME, ACCEPTED], true, true),
        ] {
            let receipt = run_after(&setup)
                .close_requested()
                .expect("closing ends an unfinished run");
            assert_eq!(receipt.stage(), "close-before-complete");
            assert_eq!(receipt.status(), NativeSmokeStatus::Fail);
            assert_eq!(receipt.initial_render(), initial_render);
            assert_eq!(receipt.interaction_accepted(), interaction_accepted);
            assert!(!receipt.post_interaction_render());
            assert!(
                validate_native_smoke_receipt(&receipt).is_empty(),
                "{:?}",
                validate_native_smoke_receipt(&receipt)
            );
        }
    }

    #[test]
    fn a_run_passes_only_after_a_frame_then_an_accepted_interaction_then_another_frame() {
        let mut run = SmokeRun::new(host_backend());
        assert_eq!(run.progress(), SmokeProgress::Starting);
        assert!(
            run.observe(ACCEPTED).is_none(),
            "an interaction before any frame is not progress"
        );
        assert_eq!(run.progress(), SmokeProgress::Starting);
        assert!(run.observe(FRAME).is_none());
        assert_eq!(run.progress(), SmokeProgress::InitialRender);
        assert!(
            run.observe(FRAME).is_none(),
            "a second frame without an interaction does not complete the run"
        );
        assert_eq!(run.progress(), SmokeProgress::InitialRender);
        assert!(run.observe(ACCEPTED).is_none());
        assert_eq!(run.progress(), SmokeProgress::InteractionAccepted);
        assert_eq!(
            run.observe(FRAME),
            Some(passed()),
            "the frame after the accepted interaction is the post-interaction render"
        );
    }

    #[test]
    fn every_receipt_a_run_writes_names_the_path_that_run_took() {
        for path in TargetFamily::of(crate::TARGET_TRIPLE).runtime_backends() {
            let receipts = [
                run_through_pass(path),
                SmokeRun::new(path).close_requested().expect("close"),
                SmokeRun::new(path).deadline_elapsed().expect("deadline"),
            ];
            for receipt in receipts {
                assert_eq!(receipt.backend, *path);
            }
        }
    }

    fn run_through_pass(backend: &'static str) -> NativeSmokeReceipt {
        let mut run = SmokeRun::new(backend);
        for event in [FRAME, ACCEPTED] {
            assert!(run.observe(event).is_none());
        }
        run.observe(FRAME).expect("a complete run passes")
    }

    #[test]
    fn the_first_ending_wins_so_a_pass_is_never_overwritten_and_a_failure_is_never_upgraded() {
        let mut passed = run_after(&[FRAME, ACCEPTED]);
        assert!(passed.observe(FRAME).is_some());
        assert!(passed.close_requested().is_none(), "close after a pass");
        assert!(passed.deadline_elapsed().is_none(), "deadline after a pass");
        assert!(passed.observe(SmokeEvent::InteractionRejected).is_none());

        let mut timed_out = run_after(&[FRAME, ACCEPTED]);
        assert!(timed_out.deadline_elapsed().is_some());
        assert!(timed_out.observe(FRAME).is_none(), "frame after a deadline");
        assert!(
            timed_out.close_requested().is_none(),
            "close after a deadline"
        );

        let mut closed = run_after(&[FRAME]);
        assert!(closed.close_requested().is_some());
        assert!(
            closed.deadline_elapsed().is_none(),
            "deadline after a close"
        );
        assert!(closed.close_requested().is_none(), "second close");
    }

    #[test]
    fn a_failed_receipt_cannot_claim_progress_its_failing_stage_rules_out() {
        let contradicts = |receipt: &NativeSmokeReceipt| {
            validate_native_smoke_receipt(receipt)
                .iter()
                .any(|issue| issue.code == NativeSmokeIssueCode::ContradictoryFailure)
        };
        let backend = host_backend();
        let mut claims_final_render = failed("timeout", "stalled");
        claims_final_render.outcome = NativeSmokeOutcome::FailedContradictory {
            stage: "timeout".to_string(),
            exit_reason: "native-smoke-failed".to_string(),
            initial_render: false,
            interaction_accepted: false,
            post_interaction_render: true,
            diagnostic: Some("stalled".to_string()),
        };
        assert!(contradicts(&claims_final_render));

        let renders_before_init = NativeSmokeReceipt::failed_at(
            backend,
            SmokeProgress::InitialRender,
            "backend-initialization",
            "no",
        );
        assert!(contradicts(&renders_before_init));
        assert!(contradicts(&NativeSmokeReceipt::failed_at(
            backend,
            SmokeProgress::InitialRender,
            "initial-render",
            "the first frame never arrived"
        )));

        assert!(
            contradicts(&NativeSmokeReceipt::failed_at(
                backend,
                SmokeProgress::Starting,
                "interaction",
                "rejected before any frame"
            )),
            "the interaction stage needs a drawn frame"
        );
        assert!(contradicts(&NativeSmokeReceipt::failed_at(
            backend,
            SmokeProgress::InteractionAccepted,
            "interaction",
            "rejected after acceptance"
        )));
        assert!(contradicts(&NativeSmokeReceipt::failed_at(
            backend,
            SmokeProgress::InitialRender,
            "post-interaction-render",
            "no accepted interaction"
        )));

        for consistent in [
            NativeSmokeReceipt::failed_at(
                backend,
                SmokeProgress::Starting,
                "initial-render",
                "no frame",
            ),
            NativeSmokeReceipt::failed_at(
                backend,
                SmokeProgress::InitialRender,
                "interaction",
                "no",
            ),
            NativeSmokeReceipt::failed_at(
                backend,
                SmokeProgress::InteractionAccepted,
                "post-interaction-render",
                "no frame",
            ),
            NativeSmokeReceipt::failed_at(
                backend,
                SmokeProgress::InitialRender,
                "timeout",
                "stalled",
            ),
        ] {
            assert!(!contradicts(&consistent), "{consistent:?}");
        }
    }

    #[test]
    fn linux_takes_wayland_whenever_it_is_offered_then_x11_and_reports_a_missing_display() {
        let both = DisplaySession {
            wayland: true,
            x11: true,
        };
        let wayland_only = DisplaySession {
            wayland: true,
            x11: false,
        };
        let x11_only = DisplaySession {
            wayland: false,
            x11: true,
        };
        let neither = DisplaySession::default();
        for target in ["x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"] {
            assert_eq!(
                windowing_backend(target, both),
                Ok(crate::BACKEND_WAYLAND),
                "winit prefers Wayland when both are present: {target}"
            );
            assert_eq!(
                windowing_backend(target, wayland_only),
                Ok(crate::BACKEND_WAYLAND)
            );
            assert_eq!(windowing_backend(target, x11_only), Ok(crate::BACKEND_X11));
            let (stage, diagnostic) =
                windowing_backend(target, neither).expect_err("no display is a preflight failure");
            assert_eq!(stage, "display-preflight");
            assert!(
                diagnostic.contains("WAYLAND_DISPLAY") && diagnostic.contains("DISPLAY"),
                "{diagnostic}"
            );
        }
    }

    #[test]
    fn windows_and_macos_need_no_display_variable_and_other_targets_are_rejected() {
        let neither = DisplaySession::default();
        assert_eq!(
            windowing_backend("x86_64-pc-windows-msvc", neither),
            Ok(crate::BACKEND_WIN32)
        );
        assert_eq!(
            windowing_backend("aarch64-apple-darwin", neither),
            Ok(crate::BACKEND_APPKIT)
        );
        for target in ["wasm32-unknown-unknown", "x86_64-unknown-freebsd"] {
            let session = DisplaySession {
                wayland: true,
                x11: true,
            };
            let (stage, _) =
                windowing_backend(target, session).expect_err("no window backend exists");
            assert_eq!(stage, "unsupported-platform", "{target}");
        }
    }

    #[test]
    fn a_preflight_failure_is_a_valid_failure_receipt_carrying_the_compiled_label() {
        let (stage, diagnostic) =
            windowing_backend("x86_64-unknown-linux-gnu", DisplaySession::default())
                .expect_err("a failure");
        let receipt = NativeSmokeReceipt::failed(crate::iced_backend(), stage, diagnostic);
        assert!(
            validate_native_smoke_receipt(&receipt).is_empty(),
            "{:?}",
            validate_native_smoke_receipt(&receipt)
        );
        assert_eq!(receipt.stage(), "display-preflight");
    }

    #[test]
    fn json_wire_format_round_trips_identically_for_pass_and_stage_failures() {
        let pass = passed();
        let pass_json: serde_json::Value =
            serde_json::to_value(&pass).expect("serialize pass receipt");
        assert_eq!(pass_json["schema"], NATIVE_SMOKE_SCHEMA);
        assert_eq!(pass_json["status"], "pass");
        assert_eq!(pass_json["stage"], "post-interaction-render");
        assert_eq!(pass_json["initial_render"], true);
        assert_eq!(pass_json["interaction_accepted"], true);
        assert_eq!(pass_json["post_interaction_render"], true);
        assert_eq!(pass_json["exit_reason"], "bounded-smoke-complete");
        assert!(pass_json["diagnostic"].is_null());
        let decoded_pass: NativeSmokeReceipt =
            serde_json::from_value(pass_json).expect("deserialize pass receipt");
        assert_eq!(decoded_pass, pass);

        let fail = NativeSmokeReceipt::deadline_exceeded(
            host_backend(),
            SmokeProgress::InitialRender,
        );
        let fail_json: serde_json::Value =
            serde_json::to_value(&fail).expect("serialize fail receipt");
        assert_eq!(fail_json["status"], "fail");
        assert_eq!(fail_json["stage"], "interaction");
        assert_eq!(fail_json["initial_render"], true);
        assert_eq!(fail_json["interaction_accepted"], false);
        assert_eq!(fail_json["post_interaction_render"], false);
        assert_eq!(fail_json["exit_reason"], "deadline-exceeded");
        let decoded_fail: NativeSmokeReceipt =
            serde_json::from_value(fail_json).expect("deserialize fail receipt");
        assert_eq!(decoded_fail, fail);
        assert!(matches!(
            decoded_fail.outcome,
            NativeSmokeOutcome::FailedAfterInitialRender { .. }
        ));
    }

    #[test]
    fn the_session_is_read_the_way_winit_reads_it_including_a_pre_connected_wayland_socket() {
        let session = |set: &[&str]| DisplaySession::from_variables(|name| set.contains(&name));
        assert_eq!(session(&[]), DisplaySession::default());
        assert_eq!(
            session(&["DISPLAY"]),
            DisplaySession {
                wayland: false,
                x11: true
            }
        );
        for wayland_variable in ["WAYLAND_DISPLAY", "WAYLAND_SOCKET"] {
            assert_eq!(
                session(&[wayland_variable]),
                DisplaySession {
                    wayland: true,
                    x11: false
                },
                "{wayland_variable}"
            );
            assert_eq!(
                windowing_backend(
                    "x86_64-unknown-linux-gnu",
                    session(&[wayland_variable, "DISPLAY"])
                ),
                Ok(crate::BACKEND_WAYLAND),
                "{wayland_variable} with DISPLAY must be recorded as Wayland, as winit takes it"
            );
        }
    }

    #[test]
    fn a_backend_panic_becomes_an_ordinary_failure_and_other_outcomes_pass_through() {
        assert_eq!(contain_backend_panic(|| Ok::<_, String>(7)), Ok(7));
        assert_eq!(
            contain_backend_panic(|| Err::<(), _>("runtime failed".to_string())),
            Err("runtime failed".to_string())
        );
        let panicked = contain_backend_panic(|| -> Result<(), String> {
            panic!("Create event loop: the display server is unreachable")
        });
        assert_eq!(
            panicked,
            Err("the native backend panicked while starting".to_string()),
            "a panic must not unwind past the receipt writer"
        );
    }
}
