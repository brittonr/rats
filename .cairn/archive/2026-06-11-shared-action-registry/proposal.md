## Why

Rats has several command surfaces that describe the same user intent in different shapes: `rat-keymap`, `rat-leaderkey`, `rat-fuzzy`, Meteorite command palette items, menu entries, toolbar buttons, shortcuts overlays, and future context menus. Without a shared action model, labels, shortcuts, enablement, and conflict diagnostics drift across renderers.

## What Changes

- Add a renderer-neutral action registry to `ratcore`.
- Define stable action descriptors with IDs, labels, descriptions, shortcuts, categories, icons, source metadata, and enablement state.
- Provide deterministic projections for keymaps, leader-key menus, command palettes, menu bars, context menus, toolbars, and shortcuts overlays.
- Report duplicate IDs and shortcut conflicts before renderer-specific adapters consume the registry.

## Impact

- **Files**: `ratcore/src/action_registry.rs`, adapter modules in `subwayrat/crates/rat-*` and `meteorite/crates/met-*`, showcase fixtures.
- **Testing**: positive registry/projection tests and negative duplicate/conflicting shortcut tests.
