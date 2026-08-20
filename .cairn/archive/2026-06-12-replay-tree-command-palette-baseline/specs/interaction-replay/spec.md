# Interaction Replay Specification Delta

## Purpose

Adds the first concrete replay adoption baseline for high-interaction widgets.

## Requirements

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
