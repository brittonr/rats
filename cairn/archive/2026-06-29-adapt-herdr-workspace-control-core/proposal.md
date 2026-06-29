## Why

Herdr demonstrates a useful terminal workspace contract: workspaces contain tabs, tabs contain panes, panes can carry task or agent status, and automation can split or start work without stealing focus. Rats already has shared docking, action registry, and terminal IDE shell pieces, but it does not yet name this higher-level workspace control model as a renderer-neutral contract.

## What Changes

- Add a renderer-neutral workspace shell model over workspaces, tabs, panes, focus, task status, diagnostics, live IDs, and durable persisted IDs.
- Add a pure control reducer for shell commands such as creating tabs, splitting panes, focusing panes, closing panes, restoring layouts, and updating task status.
- Require focus-preserving background operations so logs, previews, and task panes do not steal focus unless explicitly requested.
- Project workspace control commands through the shared action registry so keymaps, menus, command palettes, and shortcut help stay consistent.

## Impact

- **Files**: `ratcore/src/*` workspace shell modules, `ratcore/src/action/*`, `ratcore/src/docking/*`, `subwayrat/crates/rat-showcase/*`, `meteorite/crates/*` adapters as needed, docs under `docs/*`, and Cairn specs for `terminal-ide-kit`, `docking-layout`, and `action-registry`.
- **Testing**: positive and negative pure reducer tests, stale live-ID diagnostics, focus-preservation tests, action projection conflict/disabled-state tests, focused `ratcore` and showcase checks, and Cairn validation/gates.
