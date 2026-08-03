# Terminal IDE kit showcase flow

The optional terminal IDE kit is integration glue over existing Rats primitives. Applications provide project tree, buffer, diagnostics, preview, and task adapters; the shell computes stable regions and projects shared action metadata into menus, leader-key entries, keymaps, command palette rows, and shortcut help.

“Buffer adapter” here is an application capability seam, not a Rats document/view engine. Application content identity, revisions, text, save/load, views, cursors, selections and undo remain application-owned; pane summaries and replay text are not editing evidence. The evaluated shared document/view contract is deferred in `docs/editor-document-view-evaluation.md`.

## Default flow

1. Start with the default shell regions: navigation sidebar, main content, auxiliary preview, command surface, and status bar.
2. Navigate the project tree from the navigation region.
3. Invoke a command from the shared action registry and verify the same label/shortcut appears in keymap, menu, leader-key, palette, and help projections.
4. Open a diff or markdown preview in the auxiliary region.
5. Update status text from task output or diagnostics adapters.

Validation must report missing adapters, disabled actions, shortcut conflicts, and stale layout versions while still exposing a safe fallback shell layout.

## Terminal session gate

The kit is not a terminal emulator. The terminal-session exploration is deferred because no concrete native or Tauri application currently requires interactive subprocess behavior beyond task-output adapters. `docs/terminal-session-integration.md` records the source audit, four-target capability matrix, app/service/renderer ownership boundary, security and delivery criteria, dependency proof, and revisit triggers. No PTY, terminal engine, browser transport, or placeholder Ratcore session API is part of this kit.

## Workspace shell mapping

The Herdr-inspired workspace shell slice is renderer-neutral and intentionally does not own PTYs, subprocesses, sockets, browser APIs, filesystem state, or agent discovery. The shared core models workspaces, tabs, panes, live session IDs, durable persisted IDs, focus, task statuses, rollups, diagnostics, and declarative effect requests. Applications provide status adapters and execute effects; Subwayrat and Meteorite consume the same state and action projections.

Evidence added in this slice:

| Requirement | Evidence |
| --- | --- |
| `terminal_ide_kit.workspace_shell_model` | `ratcore::terminal_ide_kit::WorkspaceShellModel` construction and view-model tests cover workspaces, tabs, panes, focus, live IDs, durable IDs, statuses, rollups, and diagnostics. |
| `terminal_ide_kit.workspace_control_reducer` | `reduce_workspace_shell_command` tests cover split, focus, restore, close/status commands, invalid commands, and no-effect failure behavior. |
| `terminal_ide_kit.focus_preserving_background_ops` | Background split tests verify a new task pane is inserted while the editor pane keeps focus unless transfer is requested. |
| `terminal_ide_kit.task_status_rollups` | Rollup tests cover working, blocked, done, idle, and unknown statuses with deterministic overall status. |
| `terminal_ide_kit.workspace_shell_renderer_snapshots` | Checked `subwayrat-tui` and `meteorite-dom` artifacts for `workspace-shell.positive` and `workspace-shell.negative` live under `docs/generated/replay-snapshots/`, with BLAKE3 hashes recorded in `docs/interaction-replay-fixtures.md`. |
| `terminal_ide_kit.leader_key_workspace_replay` | Leader-key replay activates the shared `workspace.save` action through the `Workspace` submenu and records disabled/stale/unsupported diagnostics in `docs/interaction-replay-fixtures.md`. |
| `action_registry.workspace_control_projection` | Workspace action projection tests verify shared IDs, labels, shortcuts, enabled state, disabled diagnostics, and focus-policy metadata across keymap, menu, palette, and shortcut help. |
