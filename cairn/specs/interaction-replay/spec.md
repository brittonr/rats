# Interaction Replay Specification

## Purpose

Defines the `interaction-replay` capability.

## Requirements

### Requirement: Interaction replay scripts
r[interaction_replay.script] The system MUST define renderer-neutral interaction replay scripts for logical key events, mouse events, resize events, text input, command events, expected-state assertions, and fixture metadata.

#### Scenario: Logical script drives a widget model
r[interaction_replay.script.scenario]
- GIVEN a replay script containing logical input events and expected final state
- WHEN the script is replayed against a widget model
- THEN the runner applies the events in order and compares the model to the declared assertions without requiring a terminal or browser runtime.

### Requirement: Deterministic replay runner
r[interaction_replay.runner] The system MUST execute replay scripts deterministically and report malformed scripts, unsupported events, stale focus, disabled actions, and out-of-bounds inputs with stable diagnostics.

#### Scenario: Invalid replay input fails with diagnostics
r[interaction_replay.runner.scenario]
- GIVEN a replay script with an unsupported event, invalid target, or impossible geometry
- WHEN the runner validates or executes the script
- THEN it rejects the script with deterministic issue details and does not update expected snapshots.

### Requirement: Replay snapshot evidence
r[interaction_replay.snapshots] The system SHALL support deterministic state snapshots and optional renderer snapshots whose content is identified with BLAKE3 hashes.

#### Scenario: Snapshot evidence binds replay result
r[interaction_replay.snapshots.scenario]
- GIVEN a replay case with expected state and snapshot evidence
- WHEN the replay runner completes successfully
- THEN it emits stable state data and BLAKE3 snapshot hashes that can be compared in regression tests.

### Requirement: Widget replay adoption
r[interaction_replay.adoption] The system SHOULD provide replay fixtures for high-interaction widgets, including spreadsheet editing, nodegraph wiring, tree navigation, chrome menus, and leader-key selection.

#### Scenario: Complex widget behavior is replayable
r[interaction_replay.adoption.scenario]
- GIVEN a widget has multi-step focus, selection, or editing behavior
- WHEN a replay fixture exercises a happy path and a failure path
- THEN the fixture verifies the final model state and any relevant snapshot evidence.

### Requirement: High-interaction widget replay baseline
r[interaction_replay.widget_baseline] The system SHOULD include committed renderer-neutral replay fixtures for tree navigation and command palette filtering, movement, selection, cancellation, and disabled action handling.

#### Scenario: Replay drives shared widget behavior
r[interaction_replay.widget_baseline.scenario]
- GIVEN replay fixtures for tree navigation and command palette interaction
- WHEN the deterministic replay runner applies the logical events to pure widget model adapters
- THEN the resulting selected item, expansion state, filtered candidates, active row, cancellation state, and selected command match the fixture assertions.

### Requirement: Widget replay diagnostics
r[interaction_replay.widget_baseline_diagnostics] The system MUST report deterministic diagnostics for widget replay scripts that contain stale focus, out-of-bounds movement, unknown commands, malformed text input, disabled actions, or unsupported events.

#### Scenario: Invalid widget replay fails closed
r[interaction_replay.widget_baseline_diagnostics.scenario]
- GIVEN a command palette replay script tries to execute a disabled action
- WHEN the deterministic replay runner reaches that step
- THEN replay fails with a diagnostic naming the script step, widget surface, action ID, and disabled state.

### Requirement: Widget replay snapshot evidence
r[interaction_replay.widget_baseline_snapshots] The system SHALL bind accepted widget replay outcomes to deterministic state snapshots, and any renderer snapshot artifact recorded for the replay SHALL use a BLAKE3 content hash.

#### Scenario: Replay snapshot identifies accepted state
r[interaction_replay.widget_baseline_snapshots.scenario]
- GIVEN a tree replay fixture completes successfully
- WHEN snapshot evidence is emitted
- THEN the evidence records the final visible rows, selected node, expansion set, and BLAKE3 hashes for any rendered artifacts.
