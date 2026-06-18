# Interaction Replay Specification Delta

## Purpose

Extends replay from a baseline capability into a visible adoption program for high-interaction widgets with paired valid and invalid scripts.

## Requirements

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
