## Why

The action registry captures shortcuts and conflict diagnostics, and overlay/help surfaces can display them, but Rats lacks a reusable desktop keybinding editor. Applications need a shared way to list commands, capture a new shortcut, validate conflicts, reject malformed input, reset to defaults, and project the same UI into Meteorite and Subwayrat.

## What Changes

- Add a renderer-neutral keybinding editor model over action registry snapshots, user overrides, defaults, scopes, and diagnostics.
- Add a pure shortcut capture/rebind reducer that validates empty input, unsupported keys, malformed modifiers, conflicts, reserved shortcuts, and disabled actions.
- Add projections for command list, search/filter, shortcut recorder, conflict callouts, reset/clear actions, and changed-state summaries.
- Add Meteorite/Subwayrat adapters and showcase/replay evidence for happy-path rebinds and negative validation cases.

## Impact

- **Files**: `ratcore` action/keybinding modules, Meteorite components, Subwayrat overlay/widget adapters, docs, showcase/replay fixtures, and Cairn deltas under `action-registry`.
- **Testing**: pure reducer positive/negative tests, projection tests, renderer adapter smoke evidence, replay fixtures, and Cairn validation/gates.
