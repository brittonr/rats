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
