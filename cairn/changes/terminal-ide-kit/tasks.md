## Phase 1: Shell composition

- [ ] [serial] r[terminal_ide_kit.shell] Define the app shell regions, default panels, status bar, chrome, and layout composition.
- [ ] [serial] r[terminal_ide_kit.actions] Wire default action registry, keymap, leader-key, menu, and command palette integration.
- [ ] [parallel] r[terminal_ide_kit.shell.scenario] Add positive smoke tests for shell startup and default panel layout.
- [ ] [parallel] r[terminal_ide_kit.actions.scenario] Add negative tests for missing actions, disabled actions, and conflicting shortcuts.

## Phase 2: Pluggable data adapters

- [ ] [serial] r[terminal_ide_kit.adapters] Define adapters for project tree, editor buffers, preview content, diagnostics, and task output.
- [ ] [parallel] r[terminal_ide_kit.adapters.scenario] Add positive adapter fixtures for a minimal project workspace.
- [ ] [parallel] r[terminal_ide_kit.resilience.scenario] Add negative fixtures for missing project data, failed preview content, and layout restore errors.

## Phase 3: Showcase and docs

- [ ] [serial] r[terminal_ide_kit.showcase] Add a showcase flow demonstrating tree navigation, command execution, split panels, diff view, markdown preview, and status updates.

## Drain Blocker

Blocked pending product/API scope decisions for the optional IDE kit. Next best step: choose whether this lands as a new `rat-ide` integration crate, a `rat-showcase` module, or documentation-only composition examples, and approve the adapter trait boundaries for project tree, buffers, diagnostics, and previews.
