## Phase 1: Baseline and seams

- [x] [serial] r[showcase_shell.behavioral_parity.scenario] Capture current `rat-showcase` help, Typst export, tab labels, keybinding hints, and fixture/parity output as baseline evidence.
- [x] [serial] r[showcase_shell.modular_tab_shell] Define the smallest tab module contract for identity, state, action routing, rendering, help, and export participation.
- [x] [parallel] r[showcase_shell.action_routing_diagnostics] Add positive and negative tests for tab lookup and action routing before moving code.

## Phase 2: Incremental extraction

- [x] [serial] r[showcase_shell.modular_tab_shell.scenario] Extract app model, tab selection, routing, and keybinding helpers into deterministic modules.
- [x] [serial] r[showcase_shell.modular_tab_shell] Move fixture/parity/export surfaces behind tab modules without changing output ordering.
- [x] [parallel] r[showcase_shell.behavioral_parity] Extract remaining tab state/render code in package-scoped slices with tests after each group.

## Phase 3: Verification and archive

- [x] [serial] r[showcase_shell.action_routing_diagnostics.scenario] Verify invalid tab IDs, disabled actions, and unhandled keys produce deterministic no-op or diagnostic behavior.
- [x] [parallel] r[showcase_shell.behavioral_parity.scenario] Run `rat-showcase` focused help/export/check validation after the refactor.
- [x] [serial] r[showcase_shell.modular_tab_shell] Sync accepted spec updates, archive the change, and commit the completed work.
