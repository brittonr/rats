//! Renderer-neutral interaction replay scripts and deterministic runner.
//!
//! Renderer crates translate input events into [`ReplayEvent`] values and drive
//! model transitions through [`ReplayTarget`] implementations.
const EVENT_KIND_KEY: &str = "key";
const EVENT_KIND_MOUSE: &str = "mouse";
const EVENT_KIND_RESIZE: &str = "resize";
const EVENT_KIND_TEXT: &str = "text";
const EVENT_KIND_COMMAND: &str = "command";
const EVENT_KIND_WAIT: &str = "wait";
const FIELD_METADATA_NAME: &str = "metadata.name";
const FIELD_EVENT_KIND: &str = "event.kind";
const FIELD_EVENT_TARGET: &str = "event.target";
const FIELD_EVENT_TEXT: &str = "event.text";
const FIELD_MOUSE_BOUNDS: &str = "event.mouse";
const FIELD_ACTION: &str = "event.action";
const FIELD_WAIT: &str = "event.wait";
const FIELD_ASSERTION: &str = "assertion";
const STATE_ENTRY_SEPARATOR_BYTES: usize = 2;

/// Logical input event in a renderer-neutral replay script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplayEvent {
    /// Logical key press such as `Enter`, `ArrowDown`, or `Ctrl+K`.
    Key {
        /// Target focus owner for the event.
        target: String,
        /// Logical key label.
        key: String,
    },
    /// Logical mouse input against a target and cell/pixel-like coordinates.
    Mouse {
        /// Target hit-test owner for the event.
        target: String,
        /// Horizontal coordinate in the target coordinate space.
        x: u16,
        /// Vertical coordinate in the target coordinate space.
        y: u16,
    },
    /// Logical viewport resize.
    Resize {
        /// New viewport width.
        width: u16,
        /// New viewport height.
        height: u16,
    },
    /// Text input for the current target.
    Text {
        /// Target focus owner for text insertion.
        target: String,
        /// Text to insert.
        value: String,
    },
    /// Command/action activation.
    Command {
        /// Stable action ID.
        action_id: String,
    },
    /// Deterministic wait condition over explicit target state.
    Wait {
        /// Wait condition evaluated without sleeping or polling external systems.
        condition: ReplayWaitCondition,
    },
    /// Unsupported event marker used by validators and negative fixtures.
    Unsupported {
        /// Unsupported event kind label.
        kind: String,
    },
}

impl ReplayEvent {
    /// Returns the stable event kind label.
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Key { .. } => EVENT_KIND_KEY,
            Self::Mouse { .. } => EVENT_KIND_MOUSE,
            Self::Resize { .. } => EVENT_KIND_RESIZE,
            Self::Text { .. } => EVENT_KIND_TEXT,
            Self::Command { .. } => EVENT_KIND_COMMAND,
            Self::Wait { .. } => EVENT_KIND_WAIT,
            Self::Unsupported { kind } => kind.as_str(),
        }
    }
}

/// Fixture metadata attached to a replay script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayMetadata {
    /// Stable fixture ID.
    pub id: String,
    /// Human-readable fixture name.
    pub name: String,
    /// Component or widget family under test.
    pub component: String,
}

impl ReplayMetadata {
    /// Creates replay metadata.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        component: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            component: component.into(),
        }
    }
}

/// Expected final model state assertion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayAssertion {
    /// State key to compare.
    pub key: String,
    /// Expected state value.
    pub expected: String,
}

impl ReplayAssertion {
    /// Creates an expected state assertion.
    #[must_use]
    pub fn new(key: impl Into<String>, expected: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            expected: expected.into(),
        }
    }
}

/// Optional expected snapshot evidence for replay outputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplaySnapshotExpectation {
    /// Snapshot label such as `state` or `terminal`.
    pub label: String,
    /// Expected BLAKE3 hash in lowercase hex.
    pub blake3: String,
}

impl ReplaySnapshotExpectation {
    /// Creates a snapshot expectation.
    #[must_use]
    pub fn new(label: impl Into<String>, blake3: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            blake3: blake3.into(),
        }
    }
}

/// Deterministic replay wait condition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayWaitCondition {
    /// Predicate to evaluate against supplied replay target state.
    pub predicate: ReplayWaitPredicate,
    /// Bounded evaluation budget supplied as data, not wall-clock time.
    pub evaluation_budget: usize,
}

impl ReplayWaitCondition {
    /// Creates a deterministic wait condition.
    #[must_use]
    pub const fn new(predicate: ReplayWaitPredicate, evaluation_budget: usize) -> Self {
        Self {
            predicate,
            evaluation_budget,
        }
    }
}

/// Deterministic wait predicate evaluated by the pure replay runner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplayWaitPredicate {
    /// A target state key must equal an expected value.
    StateEquals {
        /// State key to inspect.
        key: String,
        /// Expected value.
        expected: String,
    },
    /// A target state key must contain a substring.
    StateContains {
        /// State key to inspect.
        key: String,
        /// Required substring.
        needle: String,
    },
    /// A snapshot byte stream must contain UTF-8 text.
    SnapshotContains {
        /// Snapshot label to inspect.
        label: String,
        /// Required text.
        needle: String,
    },
    /// The target must expose and focus a specific focus target.
    FocusTarget {
        /// Expected focus target ID.
        target: String,
    },
    /// A target diagnostic event must be present.
    DiagnosticPresent {
        /// Stable diagnostic event code.
        code: String,
    },
    /// Unsupported predicate marker used by negative fixtures.
    Unsupported {
        /// Unsupported predicate label.
        predicate: String,
    },
}

/// Renderer-neutral replay script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayScript {
    /// Fixture metadata.
    pub metadata: ReplayMetadata,
    /// Logical events applied in order.
    pub events: Vec<ReplayEvent>,
    /// Expected final state assertions.
    pub assertions: Vec<ReplayAssertion>,
    /// Optional snapshot expectations.
    pub snapshots: Vec<ReplaySnapshotExpectation>,
}

impl ReplayScript {
    /// Creates a replay script with metadata.
    #[must_use]
    pub fn new(metadata: ReplayMetadata) -> Self {
        Self {
            metadata,
            events: Vec::new(),
            assertions: Vec::new(),
            snapshots: Vec::new(),
        }
    }

    /// Adds a logical event.
    #[must_use]
    pub fn with_event(mut self, event: ReplayEvent) -> Self {
        self.events.push(event);
        self
    }

    /// Adds an expected final-state assertion.
    #[must_use]
    pub fn with_assertion(mut self, assertion: ReplayAssertion) -> Self {
        self.assertions.push(assertion);
        self
    }

    /// Adds an expected snapshot hash.
    #[must_use]
    pub fn with_snapshot(mut self, snapshot: ReplaySnapshotExpectation) -> Self {
        self.snapshots.push(snapshot);
        self
    }
}

/// Stable replay diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReplayIssueCode {
    /// Fixture metadata is missing a required value.
    MissingMetadata,
    /// Event kind is unsupported by the replay core or target.
    UnsupportedEvent,
    /// Event target does not match the target's current focus owner.
    StaleFocus,
    /// A command action is unknown to the target.
    UnknownCommand,
    /// A command action is disabled.
    DisabledAction,
    /// Mouse coordinates exceed the target bounds.
    OutOfBoundsMouse,
    /// Keyboard movement cannot move past a boundary.
    OutOfBoundsMovement,
    /// Text event is empty.
    EmptyText,
    /// Text event contains malformed input for the target.
    MalformedText,
    /// Expected assertion does not match final state.
    AssertionMismatch,
    /// Snapshot hash does not match expected evidence.
    SnapshotMismatch,
    /// Wait predicate is unsupported.
    UnsupportedWaitPredicate,
    /// Wait condition referenced a missing target, snapshot, state key, or diagnostic.
    MissingWaitTarget,
    /// Wait condition remained unmet for the supplied evaluation budget.
    WaitConditionUnmet,
    /// Wait condition requested impossible geometry.
    ImpossibleGeometry,
}

/// Deterministic replay diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayIssue {
    /// Stable issue code.
    pub code: ReplayIssueCode,
    /// Field or logical path associated with the issue.
    pub field: String,
    /// Human-readable diagnostic message.
    pub message: String,
}

impl ReplayIssue {
    fn new(code: ReplayIssueCode, field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code,
            field: field.into(),
            message: message.into(),
        }
    }
}

/// Result of a replay execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayReport {
    /// Final deterministic model state.
    pub state: std::collections::BTreeMap<String, String>,
    /// BLAKE3 hash of the final state snapshot.
    pub state_hash: String,
    /// Snapshot hashes emitted by the run.
    pub snapshots: Vec<ReplaySnapshotExpectation>,
    /// Deterministic issues found during validation or execution.
    pub issues: Vec<ReplayIssue>,
}

impl ReplayReport {
    /// Returns true when the replay completed without issues.
    #[must_use]
    pub fn is_success(&self) -> bool {
        self.issues.is_empty()
    }
}

/// Pure adapter implemented by model-specific replay harnesses.
pub trait ReplayTarget {
    /// Returns currently focusable target IDs.
    fn focus_targets(&self) -> std::collections::BTreeSet<String>;
    /// Returns the active focus target ID.
    fn focused_target(&self) -> Option<String>;
    /// Returns viewport or logical input bounds.
    fn bounds(&self) -> (u16, u16);
    /// Returns true when an action is known to the target.
    fn action_known(&self, action_id: &str) -> bool {
        self.action_enabled(action_id)
    }
    /// Returns true when an action is enabled.
    fn action_enabled(&self, action_id: &str) -> bool;
    /// Returns target-specific event diagnostics before mutation.
    fn validate_event(&self, _event: &ReplayEvent) -> Vec<ReplayIssue> {
        Vec::new()
    }
    /// Applies a valid event to the model.
    fn apply_event(&mut self, event: &ReplayEvent);
    /// Returns deterministic final state key/value pairs.
    fn snapshot_state(&self) -> std::collections::BTreeMap<String, String>;
    /// Returns optional renderer or artifact snapshot bytes by label.
    fn snapshot_bytes(&self, _label: &str) -> Option<Vec<u8>> {
        None
    }
    /// Returns stable diagnostic event codes emitted by the target.
    fn diagnostic_events(&self) -> std::collections::BTreeSet<String> {
        std::collections::BTreeSet::new()
    }
}

mod runner;
pub use runner::{blake3_hex, run_replay, state_snapshot_hash};
mod widgets;
pub use widgets::{
    CommandPaletteReplayTarget, ReplayCommandAction, ReplayTreeNode, TreeReplayTarget,
    WorkspaceShellReplayEvidence, WorkspaceShellReplayEvidenceRow, WorkspaceShellReplayTarget,
    command_palette_replay_script, tree_navigation_replay_script,
    workspace_shell_negative_replay_script, workspace_shell_positive_replay_script,
    workspace_shell_replay_evidence, workspace_shell_replay_target,
};

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
