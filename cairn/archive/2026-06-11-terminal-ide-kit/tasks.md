## Phase 1: Shell composition

- [x] [serial] r[terminal_ide_kit.shell] Define the app shell regions, default panels, status bar, chrome, and layout composition.
- [x] [serial] r[terminal_ide_kit.actions] Wire default action registry, keymap, leader-key, menu, and command palette integration.
- [x] [parallel] r[terminal_ide_kit.shell.scenario] Add positive smoke tests for shell startup and default panel layout.
- [x] [parallel] r[terminal_ide_kit.actions.scenario] Add negative tests for missing actions, disabled actions, and conflicting shortcuts.

## Phase 2: Pluggable data adapters

- [x] [serial] r[terminal_ide_kit.adapters] Define adapters for project tree, editor buffers, preview content, diagnostics, and task output.
- [x] [parallel] r[terminal_ide_kit.adapters.scenario] Add positive adapter fixtures for a minimal project workspace.
- [x] [parallel] r[terminal_ide_kit.resilience.scenario] Add negative fixtures for missing project data, failed preview content, and layout restore errors.

## Phase 3: Showcase and docs

- [x] [serial] r[terminal_ide_kit.showcase] Add a showcase flow demonstrating tree navigation, command execution, split panels, diff view, markdown preview, and status updates.

## Drain Resolution

Resolved by approving this as a pure `ratcore` optional integration model plus documentation-only showcase flow for this slice. Application data remains adapter-owned.
