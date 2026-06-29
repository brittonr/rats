# Terminal Ide Kit Specification Delta

## Purpose

Requires terminal IDE workspace shell behavior to publish deterministic replay evidence.

## Requirements

### Requirement: Workspace shell replay evidence
r[terminal_ide_kit.workspace_shell_replay_evidence] The system SHOULD publish deterministic replay evidence for workspace shell behavior, including focus changes, preserve-focus background operations, task status rollups, layout transitions, disabled actions, stale live IDs, and missing-adapter diagnostics.

#### Scenario: Replay evidence records workspace shell behavior
r[terminal_ide_kit.workspace_shell_replay_evidence.scenario]
- GIVEN workspace shell replay fixtures have executed against the pure shell model
- WHEN fixture coverage or documentation evidence is generated
- THEN it lists the covered workspace shell scenarios, positive scripts, negative scripts, diagnostics, final state summaries, and BLAKE3 hashes for emitted snapshot artifacts.
