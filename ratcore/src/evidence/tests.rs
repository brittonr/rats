use super::*;

const TARGET_EDITOR: &str = "editor";
const TARGET_TREE: &str = "tree";
const TARGET_COMMAND_PALETTE: &str = "command-palette";
const ACTION_SAVE: &str = "save";
const ACTION_DISABLED: &str = "disabled";
const ACTION_UNKNOWN: &str = "unknown";
const SNAPSHOT_RENDER: &str = "render";
const DEMO_WIDTH: u16 = 10;
const DEMO_HEIGHT: u16 = 4;
const OUT_OF_BOUNDS_COORDINATE: u16 = 99;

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
            width: DEMO_WIDTH,
            height: DEMO_HEIGHT,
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

    fn action_known(&self, action_id: &str) -> bool {
        matches!(action_id, ACTION_SAVE | ACTION_DISABLED)
    }

    fn action_enabled(&self, action_id: &str) -> bool {
        action_id == ACTION_SAVE
    }

    fn apply_event(&mut self, event: &ReplayEvent) {
        match event {
            ReplayEvent::Text { value, .. } => self.text.push_str(value),
            ReplayEvent::Key { key, .. } if key == "Tab" => self.focus = TARGET_TREE.to_string(),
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
            x: OUT_OF_BOUNDS_COORDINATE,
            y: OUT_OF_BOUNDS_COORDINATE,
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

#[test]
fn tree_navigation_baseline_replays_and_hashes_state() {
    let mut target = tree_target();
    let script = tree_navigation_replay_script();

    let outcome = run_replay(&script, &mut target);

    assert!(outcome.is_success());
    assert_eq!(
        outcome.state.get("selected_node"),
        Some(&"src/lib.rs".to_string())
    );
    assert_eq!(outcome.state_hash, script.snapshots[0].blake3);
}

#[test]
fn command_palette_baseline_replays_filter_and_selection() {
    let mut target = command_palette_target();
    let script = command_palette_replay_script();

    let outcome = run_replay(&script, &mut target);

    assert!(outcome.is_success());
    assert_eq!(
        outcome.state.get("selected_action"),
        Some(&"action.open".to_string())
    );
    assert_eq!(outcome.state_hash, script.snapshots[0].blake3);
}

#[test]
fn widget_replay_reports_boundaries_unknown_commands_and_malformed_text() {
    let mut tree = tree_target();
    let tree_script = ReplayScript::new(ReplayMetadata::new("tree.bad", "bad tree", "tree"))
        .with_event(ReplayEvent::Key {
            target: TARGET_TREE.to_string(),
            key: "ArrowUp".to_string(),
        })
        .with_event(ReplayEvent::Command {
            action_id: ACTION_UNKNOWN.to_string(),
        });

    let tree_outcome = run_replay(&tree_script, &mut tree);

    assert_issue(&tree_outcome, ReplayIssueCode::OutOfBoundsMovement);
    assert_issue(&tree_outcome, ReplayIssueCode::UnknownCommand);

    let mut palette = command_palette_target();
    let palette_script = ReplayScript::new(ReplayMetadata::new(
        "palette.bad",
        "bad palette",
        "command-palette",
    ))
    .with_event(ReplayEvent::Text {
        target: TARGET_COMMAND_PALETTE.to_string(),
        value: "bad\ntext".to_string(),
    });

    let palette_outcome = run_replay(&palette_script, &mut palette);

    assert_issue(&palette_outcome, ReplayIssueCode::MalformedText);
}

#[test]
fn widget_replay_disabled_action_diagnostic_names_step_surface_and_action() {
    let mut target = command_palette_target();
    let script = ReplayScript::new(ReplayMetadata::new(
        "palette.disabled",
        "disabled palette action",
        "command-palette",
    ))
    .with_event(ReplayEvent::Command {
        action_id: ACTION_DISABLED.to_string(),
    });

    let outcome = run_replay(&script, &mut target);

    assert_issue(&outcome, ReplayIssueCode::DisabledAction);
    let issue = outcome
        .issues
        .iter()
        .find(|issue| issue.code == ReplayIssueCode::DisabledAction)
        .expect("disabled action diagnostic exists");
    assert!(issue.message.contains("step 1"));
    assert!(issue.message.contains(TARGET_COMMAND_PALETTE));
    assert!(issue.message.contains(ACTION_DISABLED));
    assert!(issue.message.contains("disabled state"));
}

fn tree_target() -> TreeReplayTarget {
    TreeReplayTarget::new(vec![
        ReplayTreeNode::new("src").with_child(ReplayTreeNode::new("src/lib.rs")),
        ReplayTreeNode::new("README.md"),
    ])
}

fn command_palette_target() -> CommandPaletteReplayTarget {
    CommandPaletteReplayTarget::new(vec![
        ReplayCommandAction::enabled("action.open", "Open file"),
        ReplayCommandAction::disabled(ACTION_DISABLED, "Build project"),
    ])
}

fn assert_issue(report: &ReplayReport, code: ReplayIssueCode) {
    assert!(report.issues.iter().any(|issue| issue.code == code));
}
