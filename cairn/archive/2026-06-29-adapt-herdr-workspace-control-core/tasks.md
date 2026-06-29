## Phase 1: Shared model and ID safety

- [x] [serial] r[terminal_ide_kit.workspace_shell_model] Define the pure workspace, tab, pane, focus, status, and diagnostic model in `ratcore` with positive construction tests.
- [x] [serial] r[docking_layout.live_vs_durable_ids] Add durable-vs-live ID validation with negative tests for stale live IDs and duplicate persisted IDs.
- [x] [parallel] r[terminal_ide_kit.task_status_rollups] Add status rollup logic for pane, tab, and workspace summaries with positive and unknown-status tests.

## Phase 2: Commands and projections

- [x] [serial] r[terminal_ide_kit.workspace_control_reducer] Implement the pure command reducer for create, split, focus, close, restore, and status-update commands with invalid-command diagnostics.
- [x] [serial] r[terminal_ide_kit.focus_preserving_background_ops] Prove background split/tab commands preserve focus unless the command requests focus transfer.
- [x] [parallel] r[action_registry.workspace_control_projection] Project workspace commands into shared action descriptors and verify disabled/unsupported commands fail closed across projections.

## Phase 3: Evidence and documentation

- [x] [parallel] r[terminal_ide_kit.workspace_shell_model.scenario] Document the Herdr-inspired mapping in the terminal IDE kit or workspace shell docs without claiming PTY/process ownership.
- [x] [serial] r[action_registry.workspace_control_projection.scenario] Update showcase or parity evidence to show one workspace command across menu, palette, keymap, and help surfaces.
- [x] [serial] [depends:verification] Run focused `ratcore` checks, relevant showcase checks, pre-commit or documented blocker, and Cairn validation/gates.
