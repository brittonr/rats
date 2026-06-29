## Phase 1: Artifact contract

- [x] [serial] r[interaction_replay.renderer_snapshot_artifacts] Define deterministic workspace shell replay renderer artifact metadata, generation, and validation.
- [x] [serial] r[interaction_replay.renderer_snapshot_artifacts] Add positive tests for generated positive/negative DOM/TUI artifacts and checked-in byte parity.
- [x] [serial] r[interaction_replay.renderer_snapshot_artifacts] Add negative tests for missing fixture evidence, duplicate artifact identity, stale hashes, unsupported renderers, and empty artifact bytes.

## Phase 2: Renderer evidence publication

- [x] [parallel] r[terminal_ide_kit.workspace_shell_renderer_snapshots] Surface workspace shell replay artifact evidence for Meteorite DOM and Subwayrat TUI projections.
- [x] [parallel] r[terminal_ide_kit.workspace_shell_renderer_snapshots.scenario] Update replay, terminal IDE, and renderer parity documentation with artifact paths and BLAKE3 evidence.

## Phase 3: Validation

- [x] [serial] [depends:verification] Run baseline/focused ratcore validation, renderer-focused checks where relevant, quality or documented blocker, and Cairn validation/gates.
