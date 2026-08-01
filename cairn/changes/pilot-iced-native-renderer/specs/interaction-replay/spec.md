# Interaction Replay Specification Delta

## Purpose

Adds deterministic Iced semantic replay evidence for the shared workspace-shell scripts.

## ADDED Requirements

### Requirement: Iced renderer replay artifacts

r[interaction_replay.iced_renderer_artifacts] The system SHALL replay the existing workspace-shell positive and negative scripts through an Iced adapter and record deterministic authoritative state plus an Iced-labeled semantic projection artifact with adapter identity and BLAKE3 hash.

#### Scenario: Iced replay evidence matches shared outcomes

r[interaction_replay.iced_renderer_artifacts.scenario]
- GIVEN the accepted workspace-shell scripts and initial model
- WHEN the Iced adapter completes replay
- THEN state, focus, task rollups, effects, and diagnostics MUST match the shared reducer outcome, artifact metadata and hash MUST validate, and semantic projection evidence MUST NOT be labeled as a live visual snapshot.