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

### Requirement: Replay adoption matrix
r[interaction_replay.adoption_matrix] The system SHALL publish a deterministic replay adoption matrix that maps each high-interaction widget surface to fixture IDs, pure model adapter support, expected state assertions, renderer snapshot status, evidence hashes, unsupported reasons, and next adoption action.

#### Scenario: Matrix exposes replay coverage gaps
r[interaction_replay.adoption_matrix.scenario]
- GIVEN the workspace contains high-interaction widgets with partial replay coverage
- WHEN replay fixture documentation or validation evidence is generated
- THEN the matrix lists covered widgets, missing pure adapters, missing negative scripts, renderer snapshot status, and explicit unsupported reasons without silently omitting gaps.

### Requirement: Negative replay pack
r[interaction_replay.negative_replay_pack] The system MUST pair every newly adopted high-interaction replay fixture group with at least one valid multi-step script and one invalid or boundary script covering stale focus, disabled actions, malformed text input, out-of-bounds movement, unsupported events, or impossible geometry.

#### Scenario: Invalid replay leaves state unchanged
r[interaction_replay.negative_replay_pack.scenario]
- GIVEN a replay script for a widget surface contains a disabled action, stale focus target, or out-of-bounds movement
- WHEN the deterministic replay runner evaluates the script
- THEN replay fails with a stable diagnostic naming the script step and issue class, and the previously accepted widget state remains unchanged.

### Requirement: Deterministic wait conditions
r[interaction_replay.wait_conditions] The system MUST support deterministic replay wait conditions over explicit workspace shell state, pane content snapshots, task status updates, layout summaries, focus targets, and diagnostic events supplied to the replay runner.

#### Scenario: Wait condition observes supplied state
r[interaction_replay.wait_conditions.scenario]
- GIVEN a replay script waits for a pane status to become done and the runner receives an ordered status-update event for that pane
- WHEN the wait condition is evaluated against the supplied event sequence
- THEN the runner completes the wait deterministically without sleeping, polling a terminal, reading process output, or depending on wall-clock time.

### Requirement: Wait diagnostics
r[interaction_replay.wait_diagnostics] The system MUST fail closed with deterministic diagnostics when a wait condition references a missing target, uses an unsupported predicate, remains unmet within the supplied evaluation budget, observes stale focus, tries a disabled command, or targets impossible geometry.

#### Scenario: Failed wait preserves accepted state
r[interaction_replay.wait_diagnostics.scenario]
- GIVEN a replay script waits for a pane content snapshot that is never supplied
- WHEN the replay runner exhausts the supplied evaluation budget
- THEN replay fails with a stable wait diagnostic naming the script step and predicate, preserves the last accepted state, and does not update accepted snapshot evidence.

### Requirement: Workspace shell replay fixtures
r[interaction_replay.workspace_shell_fixtures] The system SHALL include workspace shell replay fixtures with at least one valid multi-step script and one invalid or boundary script for split, focus, preserve-focus background creation, task status updates, stale live IDs, disabled commands, missing adapters, unsupported predicates, and layout transition assertions.

#### Scenario: Workspace replay covers no-focus behavior
r[interaction_replay.workspace_shell_fixtures.scenario]
- GIVEN a workspace shell replay fixture starts with an editor pane focused
- WHEN the script creates a background task pane with a preserve-focus policy and waits for the task status to become working
- THEN the replay verifies the new pane, preserved editor focus, task status rollup, and deterministic state snapshot.

### Requirement: Renderer snapshot artifacts
r[interaction_replay.renderer_snapshot_artifacts] The system SHALL generate deterministic renderer snapshot artifacts for workspace shell replay fixtures, with fixture ID, renderer label, artifact path, generator identity, artifact bytes, and BLAKE3 content hash recorded for each artifact.

#### Scenario: Renderer artifact evidence binds replay output
r[interaction_replay.renderer_snapshot_artifacts.scenario]
- GIVEN workspace shell positive and negative replay fixtures have executed against the pure replay target
- WHEN renderer snapshot artifacts are generated for DOM and TUI projections
- THEN each artifact records the source fixture, renderer label, artifact path, generator identity, deterministic bytes, and BLAKE3 content hash without requiring browser or terminal runtime execution.

#### Scenario: Invalid renderer artifact evidence fails closed
r[interaction_replay.renderer_snapshot_artifacts.invalid]
- GIVEN renderer snapshot evidence references a missing fixture, duplicate artifact identity, unsupported renderer, stale hash, or empty artifact bytes
- WHEN the artifact validator evaluates the evidence
- THEN it reports deterministic diagnostics and rejects the evidence without rewriting accepted replay snapshots.

### Requirement: Leader-key replay fixtures
r[interaction_replay.leader_key_fixtures] The system SHALL include renderer-neutral leader-key replay fixtures with at least one valid multi-step script and one invalid or boundary script covering submenu navigation, action activation, disabled actions, stale focus targets, and unsupported keys.

#### Scenario: Leader-key replay drives shared menu state
r[interaction_replay.leader_key_fixtures.scenario]
- GIVEN a leader-key replay fixture starts with a deterministic root menu and workspace submenu
- WHEN the script opens the submenu and activates an action
- THEN the replay verifies the current menu path, selected action, closed menu state, and deterministic state snapshot.

#### Scenario: Invalid leader-key replay fails closed
r[interaction_replay.leader_key_fixtures.invalid]
- GIVEN a leader-key replay script targets a disabled action, stale focus owner, or unsupported key
- WHEN the deterministic replay runner evaluates the script
- THEN it reports stable diagnostics and preserves the last accepted leader-key state without dispatching an action.

### Requirement: Pointer and mouse replay fixtures
r[interaction_replay.pointer_mouse_fixtures] The system SHALL include renderer-neutral pointer and mouse replay fixtures with valid and invalid scripts covering click, double-click, context or nonprimary action, hover, wheel or scroll, drag start, captured drag update, release, cancel, selection modifiers, stale targets, disabled regions, out-of-bounds coordinates, unsupported pointer kinds, and impossible geometry.

#### Scenario: Mouse replay drives accepted widget state
r[interaction_replay.pointer_mouse_fixtures.scenario]
- GIVEN a mouse replay fixture targets a high-interaction surface with deterministic hit maps and shared pointer reducers
- WHEN valid click, wheel, hover, drag, release, and context interactions are replayed
- THEN the fixture verifies final model state, routed target IDs, interaction classes, diagnostics absence, and BLAKE3 state or snapshot evidence where artifacts are generated.

#### Scenario: Invalid mouse replay fails closed
r[interaction_replay.pointer_mouse_fixtures.invalid]
- GIVEN a mouse replay fixture contains a stale captured target, disabled hit region, missing drag start, unsupported pointer kind, out-of-bounds coordinate, or impossible geometry
- WHEN the replay runner evaluates the script
- THEN replay fails with a stable diagnostic naming the script step and issue class, and the last accepted state and snapshot evidence remain unchanged.

### Requirement: Pointer renderer snapshot artifacts
r[interaction_replay.pointer_renderer_snapshot_artifacts] The system SHOULD generate deterministic renderer snapshot artifacts or route-summary artifacts for mouse replay fixtures, with fixture ID, renderer label, adapter identity, artifact path, artifact bytes or summary content, and BLAKE3 content hash recorded for each artifact.

#### Scenario: Renderer pointer artifact binds replay output
r[interaction_replay.pointer_renderer_snapshot_artifacts.scenario]
- GIVEN a pointer replay fixture has accepted shared route outcomes and a renderer projection for DOM or TUI
- WHEN snapshot or route-summary artifacts are generated
- THEN each artifact records the fixture, renderer, adapter identity, deterministic content, and BLAKE3 hash without requiring live browser or terminal execution.

### Requirement: Full mouse support status
r[interaction_replay.full_mouse_support_status] The system MUST publish full mouse support status from replay and parity evidence, distinguishing complete support, partial support, unsupported backend capabilities, blocked surfaces, and intentionally divergent renderer behavior.

#### Scenario: Status answer cites evidence rows
r[interaction_replay.full_mouse_support_status.scenario]
- GIVEN a maintainer asks whether full mouse support is available
- WHEN the status documentation is generated or updated
- THEN it cites replay fixtures, renderer parity rows, smoke checks, unsupported reasons, and next actions instead of relying on an informal yes/no claim.

### Requirement: Iced renderer replay artifacts

r[interaction_replay.iced_renderer_artifacts] The system SHALL replay the existing workspace-shell positive and negative scripts through an Iced adapter and record deterministic authoritative state plus an Iced-labeled semantic projection artifact with adapter identity and BLAKE3 hash.

#### Scenario: Iced replay evidence matches shared outcomes

r[interaction_replay.iced_renderer_artifacts.scenario]
- GIVEN the accepted workspace-shell scripts and initial model
- WHEN the Iced adapter completes replay
- THEN state, focus, task rollups, effects, and diagnostics MUST match the shared reducer outcome, artifact metadata and hash MUST validate, and semantic projection evidence MUST NOT be labeled as a live visual snapshot.
