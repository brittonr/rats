## Phase 1: Boundaries and public API

- [x] [serial] r[terminal_ide_kit.workspace_shell_module_boundaries] Inventory current workspace shell responsibilities and define the target `ids`, `model`, `status`, `diagnostics`, `action`, `reducer`, `projection`, `validation`, and `fixtures` modules.
- [x] [serial] r[terminal_ide_kit.workspace_shell_public_api_stability] Add or confirm public re-export coverage so existing `ratcore::terminal_ide_kit` consumers continue compiling after implementation files move.
- [x] [parallel] r[terminal_ide_kit.workspace_shell_purity_boundary] Add purity evidence or static checks that new workspace shell modules remain renderer-neutral and I/O-free.

## Phase 2: Extraction

- [x] [serial] r[terminal_ide_kit.workspace_shell_module_boundaries.scenario] Move identifiers, model types, diagnostics, status rollups, commands, reducers, projections, validation, and fixtures into responsibility-focused modules.
- [x] [parallel] r[terminal_ide_kit.workspace_shell_split_tests] Split tests so module-level invariants are covered while preserving reducer integration coverage.
- [x] [parallel] r[terminal_ide_kit.workspace_shell_purity_boundary.scenario] Verify extracted modules do not import ratatui, Dioxus, filesystem, process, terminal, browser, clock, or environment dependencies.

## Phase 3: Verification

- [x] [serial] r[terminal_ide_kit.workspace_shell_split_tests.scenario] Run positive and negative tests for valid commands, duplicate IDs, stale live IDs, disabled actions, unsupported restore shapes, status rollups, and projection stability.
- [x] [parallel] r[terminal_ide_kit.workspace_shell_public_api_stability.scenario] Verify Terminal IDE showcase and workspace shell renderer consumers compile through the preserved exports.
- [x] [serial] [depends:verification] Run focused `ratcore` validation and Cairn validation/gates for `decompose-workspace-shell-core`.
