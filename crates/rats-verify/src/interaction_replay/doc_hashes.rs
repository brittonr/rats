//! Re-asserts the hashes recorded in `docs/interaction-replay-fixtures.md`.
//!
//! The document is a compatibility contract: the deterministic-simulation
//! pilot probe/receipt bytes, every replay state/snapshot hash, the legacy
//! collection receipt, and every checked renderer artifact hash must stay
//! byte-identical. This test recomputes each value from the fixture and
//! artifact sources instead of trusting the document's prose.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use ratcore::hash::blake3_hex;
use ratcore::viewport::{Movement, ViewportState};

use super::{
    CommandPaletteReplayTarget, ReplayCommandAction, ReplayTreeNode, TreeReplayTarget,
    command_palette_replay_script, leader_key_replay_summary, pointer_mouse_replay_proof,
    run_replay, tree_navigation_replay_script, workspace_shell_replay_evidence,
};

const DOCUMENT: &str = include_str!("../../../../docs/interaction-replay-fixtures.md");

const ARTIFACTS: &[&str] = &[
    "docs/generated/replay-snapshots/workspace-shell-positive.subwayrat.txt",
    "docs/generated/replay-snapshots/workspace-shell-positive.meteorite.html",
    "docs/generated/replay-snapshots/workspace-shell-negative.subwayrat.txt",
    "docs/generated/replay-snapshots/workspace-shell-negative.meteorite.html",
    "docs/generated/iced/workspace-shell-positive.iced-semantic.txt",
    "docs/generated/iced/workspace-shell-negative.iced-semantic.txt",
    "docs/generated/replay-snapshots/full-mouse-positive.subwayrat.txt",
    "docs/generated/replay-snapshots/full-mouse-positive.meteorite.html",
    "docs/generated/replay-snapshots/full-mouse-negative.subwayrat.txt",
    "docs/generated/replay-snapshots/full-mouse-negative.meteorite.html",
];

const PILOT_ARTIFACTS: &[&str] = &[
    "docs/generated/simulation/headless-probes.txt",
    "docs/generated/simulation/headless-receipts.txt",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Extracts every 64-character lowercase hexadecimal run in the document.
fn documented_hashes() -> BTreeSet<String> {
    let mut hashes = BTreeSet::new();
    for word in DOCUMENT.split(|character: char| !character.is_ascii_hexdigit()) {
        if word.len() == 64
            && word
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            hashes.insert(word.to_string());
        }
    }
    hashes
}

fn artifact_hash(path: &str) -> String {
    let bytes =
        std::fs::read(root().join(path)).unwrap_or_else(|error| panic!("read {path}: {error}"));
    blake3_hex(&bytes)
}

fn tree_state_hash() -> String {
    let mut target = TreeReplayTarget::new(vec![
        ReplayTreeNode::new("src").with_child(ReplayTreeNode::new("src/lib.rs")),
        ReplayTreeNode::new("README.md"),
    ])
    .expect("fixture tree is valid");
    run_replay(&tree_navigation_replay_script(), &mut target).state_hash
}

fn command_palette_state_hash() -> String {
    let mut target = CommandPaletteReplayTarget::new(vec![
        ReplayCommandAction::enabled("action.open", "Open file"),
        ReplayCommandAction::disabled("action.disabled", "Build project"),
    ]);
    run_replay(&command_palette_replay_script(), &mut target).state_hash
}

/// Recomputes the legacy uniform viewport receipt pinned by the Ratcore test.
fn collection_legacy_receipt() -> String {
    let empty = ViewportState::new(0, 4).expect("empty viewport");
    let single = ViewportState::new(1, 4).expect("single viewport");
    let normal = ViewportState::new(10, 4).expect("normal viewport");
    let paged = normal.clone().move_cursor(Movement::PageDown);
    let canonical = format!(
        "empty={}:{}\nsingle={}:{}\nnormal={}:{}\npaged={}:{}:cursor={}\n",
        empty.visible_range().start,
        empty.visible_range().end,
        single.visible_range().start,
        single.visible_range().end,
        normal.visible_range().start,
        normal.visible_range().end,
        paged.visible_range().start,
        paged.visible_range().end,
        paged.cursor(),
    );
    blake3_hex(canonical.as_bytes())
}

fn computed_hashes() -> BTreeSet<String> {
    let mut hashes = BTreeSet::new();
    hashes.insert(tree_state_hash());
    hashes.insert(command_palette_state_hash());
    for row in leader_key_replay_summary().rows {
        hashes.insert(row.state_hash);
    }
    for row in pointer_mouse_replay_proof().rows {
        hashes.insert(row.state_hash);
        hashes.insert(row.route_summary_hash);
    }
    for row in workspace_shell_replay_evidence().rows {
        hashes.insert(row.state_hash);
        hashes.insert(row.snapshot_hash);
    }
    hashes.insert(ratcore::focus::semantic_snapshot_hash(
        &ratcore::focus::menu_dialog_semantic_fixture(),
    ));
    hashes.insert(ratcore::focus::semantic_snapshot_hash(
        &ratcore::focus::tree_semantic_fixture(),
    ));
    hashes.insert(collection_legacy_receipt());
    for artifact in ARTIFACTS {
        hashes.insert(artifact_hash(artifact));
    }
    for artifact in PILOT_ARTIFACTS {
        hashes.insert(artifact_hash(artifact));
    }
    hashes
}

#[test]
fn documented_replay_hashes_are_reasserted() {
    let documented = documented_hashes();
    let computed = computed_hashes();

    let missing: Vec<&String> = computed.difference(&documented).collect();
    assert!(
        missing.is_empty(),
        "computed fixture hashes are not documented: {missing:?}"
    );
    let stale: Vec<&String> = documented.difference(&computed).collect();
    assert!(
        stale.is_empty(),
        "documented hashes no fixture produces: {stale:?}"
    );
}

#[test]
fn ratcore_does_not_reexport_the_moved_simulation_modules() {
    let source =
        std::fs::read_to_string(root().join("ratcore/src/lib.rs")).expect("ratcore library source");
    for line in source.lines() {
        let trimmed = line.trim_start();
        assert!(
            !trimmed.starts_with("pub mod deterministic_simulation")
                && !trimmed.starts_with("pub mod interaction_replay"),
            "ratcore still re-exports a moved simulation or replay module: {trimmed}"
        );
    }
}
