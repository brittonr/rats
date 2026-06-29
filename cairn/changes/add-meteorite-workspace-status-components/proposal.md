## Why

A shared workspace shell model needs visible Meteorite components so web applications can adopt the Herdr-inspired sidebar, tab, pane, and task-status patterns without duplicating orchestration logic. Meteorite should render shared state and dispatch typed actions, not own process supervision or agent detection.

## What Changes

- Add Meteorite workspace shell components for status sidebar, workspace summaries, tab rows, pane cards, task status badges, and diagnostic callouts.
- Make the components mouse-first with click focus, tab selection, context-menu actions, and split-border callbacks while preserving keyboard/action-registry integration.
- Render disabled actions, stale IDs, missing adapters, unsupported status providers, and restore failures visibly instead of filtering them out.
- Add `met-showcase` evidence for normal and negative workspace shell states.

## Impact

- **Files**: `meteorite/crates/met-*` component crates as needed, `meteorite/crates/met-showcase/*`, shared view-model adapters in `ratcore` or Meteorite-facing glue, docs under `docs/*`, and Cairn specs under `workspace-shell-components`.
- **Testing**: component projection tests where available, pure view-model adapter positive/negative tests, showcase smoke evidence, renderer parity documentation updates, and Cairn validation/gates.
