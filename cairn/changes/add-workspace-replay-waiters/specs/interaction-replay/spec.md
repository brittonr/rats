# Interaction Replay Specification Delta

## Purpose

Extends interaction replay with deterministic workspace shell wait conditions and fixtures inspired by Herdr's automation workflow.

## Requirements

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
