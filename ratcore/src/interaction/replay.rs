//! Renderer-neutral interaction replay scripts and deterministic runner.
//!
//! The replay core operates on logical events and small adapter traits instead
//! of terminal, browser, or application-specific event structs. Renderer crates
//! can translate their input events into [`ReplayEvent`] values, then use a
//! [`ReplayTarget`] implementation to exercise pure model transitions.

const EVENT_KIND_KEY: &str = "key";
const EVENT_KIND_MOUSE: &str = "mouse";
const EVENT_KIND_RESIZE: &str = "resize";
const EVENT_KIND_TEXT: &str = "text";
const EVENT_KIND_COMMAND: &str = "command";
const FIELD_METADATA_NAME: &str = "metadata.name";
const FIELD_EVENT_KIND: &str = "event.kind";
const FIELD_EVENT_TARGET: &str = "event.target";
const FIELD_EVENT_TEXT: &str = "event.text";
const FIELD_MOUSE_BOUNDS: &str = "event.mouse";
const FIELD_ACTION: &str = "event.action";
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
    /// A command action is disabled.
    DisabledAction,
    /// Mouse coordinates exceed the target bounds.
    OutOfBoundsMouse,
    /// Text event is empty.
    EmptyText,
    /// Expected assertion does not match final state.
    AssertionMismatch,
    /// Snapshot hash does not match expected evidence.
    SnapshotMismatch,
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
    fn new(code: ReplayIssueCode, field: &str, message: impl Into<String>) -> Self {
        Self {
            code,
            field: field.to_string(),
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
    /// Returns true when an action is enabled.
    fn action_enabled(&self, action_id: &str) -> bool;
    /// Applies a valid event to the model.
    fn apply_event(&mut self, event: &ReplayEvent);
    /// Returns deterministic final state key/value pairs.
    fn snapshot_state(&self) -> std::collections::BTreeMap<String, String>;
    /// Returns optional renderer or artifact snapshot bytes by label.
    fn snapshot_bytes(&self, _label: &str) -> Option<Vec<u8>> {
        None
    }
}

/// Executes a replay script against a target model.
#[must_use]
pub fn run_replay<T: ReplayTarget>(script: &ReplayScript, target: &mut T) -> ReplayReport {
    let mut issues = validate_script(script);

    if issues.is_empty() {
        for event in &script.events {
            let event_issues = validate_event_against_target(event, target);
            if event_issues.is_empty() {
                target.apply_event(event);
            } else {
                issues.extend(event_issues);
            }
        }
    }

    let state = target.snapshot_state();
    issues.extend(validate_assertions(&script.assertions, &state));
    let state_hash = state_snapshot_hash(&state);
    debug_assert!(!state_hash.is_empty());
    let snapshots = snapshot_hashes(script, target, &state_hash);
    debug_assert!(snapshots.iter().any(|snapshot| snapshot.label == "state"));
    issues.extend(validate_snapshots(&script.snapshots, &snapshots));

    ReplayReport {
        state,
        state_hash,
        snapshots,
        issues,
    }
}

/// Computes the BLAKE3 hash of snapshot bytes.
#[must_use]
pub fn blake3_hex(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

fn validate_script(script: &ReplayScript) -> Vec<ReplayIssue> {
    let issue_bound = script.events.len().saturating_add(1);
    let mut issues = Vec::with_capacity(issue_bound);
    debug_assert!(issues.capacity() >= issue_bound);
    debug_assert!(script.metadata.name.trim().len() <= script.metadata.name.len());
    if script.metadata.name.trim().is_empty() {
        issues.push(ReplayIssue::new(
            ReplayIssueCode::MissingMetadata,
            FIELD_METADATA_NAME,
            "replay metadata name is required",
        ));
    }
    for event in &script.events {
        match event {
            ReplayEvent::Unsupported { kind } => issues.push(ReplayIssue::new(
                ReplayIssueCode::UnsupportedEvent,
                FIELD_EVENT_KIND,
                format!("unsupported replay event kind `{kind}`"),
            )),
            ReplayEvent::Text { value, .. } if value.is_empty() => issues.push(ReplayIssue::new(
                ReplayIssueCode::EmptyText,
                FIELD_EVENT_TEXT,
                "text replay event must not be empty",
            )),
            _ => {}
        }
    }
    issues
}

fn validate_event_against_target<T: ReplayTarget>(
    event: &ReplayEvent,
    target: &T,
) -> Vec<ReplayIssue> {
    match event {
        ReplayEvent::Key {
            target: event_target,
            ..
        }
        | ReplayEvent::Text {
            target: event_target,
            ..
        } => validate_focused_target(event_target, target),
        ReplayEvent::Mouse {
            target: event_target,
            x,
            y,
        } => {
            let mut issues = validate_focused_target(event_target, target);
            let (width, height) = target.bounds();
            if *x >= width || *y >= height {
                issues.push(ReplayIssue::new(
                    ReplayIssueCode::OutOfBoundsMouse,
                    FIELD_MOUSE_BOUNDS,
                    format!("mouse coordinates ({x}, {y}) exceed bounds {width}x{height}"),
                ));
            }
            issues
        }
        ReplayEvent::Command { action_id } => {
            if target.action_enabled(action_id) {
                Vec::new()
            } else {
                vec![ReplayIssue::new(
                    ReplayIssueCode::DisabledAction,
                    FIELD_ACTION,
                    format!("action `{action_id}` is disabled"),
                )]
            }
        }
        ReplayEvent::Resize { .. } | ReplayEvent::Unsupported { .. } => Vec::new(),
    }
}

fn validate_focused_target<T: ReplayTarget>(event_target: &str, target: &T) -> Vec<ReplayIssue> {
    if !target.focus_targets().contains(event_target) {
        return vec![ReplayIssue::new(
            ReplayIssueCode::StaleFocus,
            FIELD_EVENT_TARGET,
            format!("target `{event_target}` is not focusable"),
        )];
    }
    if target.focused_target().as_deref() == Some(event_target) {
        Vec::new()
    } else {
        vec![ReplayIssue::new(
            ReplayIssueCode::StaleFocus,
            FIELD_EVENT_TARGET,
            format!("target `{event_target}` does not own focus"),
        )]
    }
}

fn validate_assertions(
    assertions: &[ReplayAssertion],
    state: &std::collections::BTreeMap<String, String>,
) -> Vec<ReplayIssue> {
    let mut issues = Vec::with_capacity(assertions.len());
    for assertion in assertions {
        if state.get(&assertion.key) != Some(&assertion.expected) {
            issues.push(ReplayIssue::new(
                ReplayIssueCode::AssertionMismatch,
                FIELD_ASSERTION,
                format!(
                    "expected `{}` to be `{}`",
                    assertion.key, assertion.expected
                ),
            ));
        }
    }
    issues
}

fn snapshot_hashes<T: ReplayTarget>(
    script: &ReplayScript,
    target: &T,
    state_hash: &str,
) -> Vec<ReplaySnapshotExpectation> {
    let snapshot_bound = script.snapshots.len().saturating_add(1);
    let mut snapshots = Vec::with_capacity(snapshot_bound);
    snapshots.push(ReplaySnapshotExpectation::new("state", state_hash));
    for expectation in &script.snapshots {
        if expectation.label == "state" {
            continue;
        }
        if let Some(bytes) = target.snapshot_bytes(&expectation.label) {
            snapshots.push(ReplaySnapshotExpectation::new(
                expectation.label.clone(),
                blake3_hex(&bytes),
            ));
        }
    }
    snapshots
}

fn validate_snapshots(
    expected: &[ReplaySnapshotExpectation],
    actual: &[ReplaySnapshotExpectation],
) -> Vec<ReplayIssue> {
    let mut issues = Vec::with_capacity(expected.len());
    for expectation in expected {
        let actual_hash = actual
            .iter()
            .find(|snapshot| snapshot.label == expectation.label)
            .map(|snapshot| snapshot.blake3.as_str());
        if actual_hash != Some(expectation.blake3.as_str()) {
            issues.push(ReplayIssue::new(
                ReplayIssueCode::SnapshotMismatch,
                expectation.label.as_str(),
                format!("snapshot `{}` hash did not match", expectation.label),
            ));
        }
    }
    issues
}

fn state_snapshot_hash(state: &std::collections::BTreeMap<String, String>) -> String {
    let byte_capacity_bytes = state
        .iter()
        .map(|(key, value)| {
            key.len()
                .saturating_add(value.len())
                .saturating_add(STATE_ENTRY_SEPARATOR_BYTES)
        })
        .sum();
    let mut bytes = Vec::with_capacity(byte_capacity_bytes);
    for (key, value) in state {
        bytes.extend_from_slice(key.as_bytes());
        bytes.push(b'=');
        bytes.extend_from_slice(value.as_bytes());
        bytes.push(b'\n');
    }
    blake3_hex(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TARGET_EDITOR: &str = "editor";
    const TARGET_TREE: &str = "tree";
    const ACTION_SAVE: &str = "save";
    const ACTION_DISABLED: &str = "disabled";
    const SNAPSHOT_RENDER: &str = "render";

    #[derive(Clone)]
    struct DemoTarget {
        focus: String,
        text: String,
        width: u16,
        height: u16,
    }

    impl DemoTarget {
        fn new() -> Self {
            Self {
                focus: TARGET_EDITOR.to_string(),
                text: String::new(),
                width: 10,
                height: 4,
            }
        }
    }

    impl ReplayTarget for DemoTarget {
        fn focus_targets(&self) -> std::collections::BTreeSet<String> {
            [TARGET_EDITOR.to_string(), TARGET_TREE.to_string()]
                .into_iter()
                .collect()
        }

        fn focused_target(&self) -> Option<String> {
            Some(self.focus.clone())
        }

        fn bounds(&self) -> (u16, u16) {
            (self.width, self.height)
        }

        fn action_enabled(&self, action_id: &str) -> bool {
            action_id == ACTION_SAVE
        }

        fn apply_event(&mut self, event: &ReplayEvent) {
            match event {
                ReplayEvent::Text { value, .. } => self.text.push_str(value),
                ReplayEvent::Key { key, .. } if key == "Tab" => {
                    self.focus = TARGET_TREE.to_string()
                }
                ReplayEvent::Resize { width, height } => {
                    self.width = *width;
                    self.height = *height;
                }
                ReplayEvent::Command { action_id } if action_id == ACTION_SAVE => {
                    self.text.push('!');
                }
                _ => {}
            }
        }

        fn snapshot_state(&self) -> std::collections::BTreeMap<String, String> {
            std::collections::BTreeMap::from([
                ("focus".to_string(), self.focus.clone()),
                ("text".to_string(), self.text.clone()),
                (
                    "size".to_string(),
                    format!("{}x{}", self.width, self.height),
                ),
            ])
        }

        fn snapshot_bytes(&self, label: &str) -> Option<Vec<u8>> {
            (label == SNAPSHOT_RENDER).then(|| format!("render:{}", self.text).into_bytes())
        }
    }

    #[test]
    fn replays_valid_script_and_hashes_snapshots() {
        let mut target = DemoTarget::new();
        let expected_render = blake3_hex(b"render:hi!");
        let script = ReplayScript::new(ReplayMetadata::new("case", "case", "demo"))
            .with_event(ReplayEvent::Text {
                target: TARGET_EDITOR.to_string(),
                value: "hi".to_string(),
            })
            .with_event(ReplayEvent::Command {
                action_id: ACTION_SAVE.to_string(),
            })
            .with_assertion(ReplayAssertion::new("text", "hi!"))
            .with_snapshot(ReplaySnapshotExpectation::new(
                SNAPSHOT_RENDER,
                expected_render,
            ));

        let outcome = run_replay(&script, &mut target);

        assert!(outcome.is_success());
        assert_eq!(outcome.state.get("text"), Some(&"hi!".to_string()));
        assert_eq!(outcome.snapshots.len(), 2);
    }

    #[test]
    fn rejects_malformed_script_before_mutation() {
        let mut target = DemoTarget::new();
        let script = ReplayScript::new(ReplayMetadata::new("bad", "", "demo"))
            .with_event(ReplayEvent::Unsupported {
                kind: "browser-pointer".to_string(),
            })
            .with_event(ReplayEvent::Text {
                target: TARGET_EDITOR.to_string(),
                value: String::new(),
            });

        let outcome = run_replay(&script, &mut target);

        assert_eq!(outcome.issues.len(), 3);
        assert_eq!(outcome.state.get("text"), Some(&String::new()));
    }

    #[test]
    fn reports_stale_focus_disabled_action_and_bounds() {
        let mut target = DemoTarget::new();
        let script = ReplayScript::new(ReplayMetadata::new("bad", "bad", "demo"))
            .with_event(ReplayEvent::Key {
                target: TARGET_TREE.to_string(),
                key: "Enter".to_string(),
            })
            .with_event(ReplayEvent::Command {
                action_id: ACTION_DISABLED.to_string(),
            })
            .with_event(ReplayEvent::Mouse {
                target: TARGET_EDITOR.to_string(),
                x: 99,
                y: 99,
            });

        let outcome = run_replay(&script, &mut target);

        assert!(
            outcome
                .issues
                .iter()
                .any(|issue| issue.code == ReplayIssueCode::StaleFocus)
        );
        assert!(
            outcome
                .issues
                .iter()
                .any(|issue| issue.code == ReplayIssueCode::DisabledAction)
        );
        assert!(
            outcome
                .issues
                .iter()
                .any(|issue| issue.code == ReplayIssueCode::OutOfBoundsMouse)
        );
    }

    #[test]
    fn reports_assertion_and_snapshot_mismatch() {
        let mut target = DemoTarget::new();
        let script = ReplayScript::new(ReplayMetadata::new("bad", "bad", "demo"))
            .with_assertion(ReplayAssertion::new("text", "expected"))
            .with_snapshot(ReplaySnapshotExpectation::new("state", "not-a-hash"));

        let outcome = run_replay(&script, &mut target);

        assert!(
            outcome
                .issues
                .iter()
                .any(|issue| issue.code == ReplayIssueCode::AssertionMismatch)
        );
        assert!(
            outcome
                .issues
                .iter()
                .any(|issue| issue.code == ReplayIssueCode::SnapshotMismatch)
        );
    }
}
