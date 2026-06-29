## Why

The action registry already projects commands into keymaps, palettes, leader-key entries, menus, toolbars, and shortcut help, but desktop menu semantics need more structure. Cross-renderer menus need nested submenus, separators, accelerators, mnemonics, checked/radio state, disabled diagnostics, and focus rules that match between Meteorite and Subwayrat.

## What Changes

- Extend shared action/menu descriptors with desktop menu groups, hierarchy, accelerators, mnemonics, checked/radio state, separators, and disabled reasons.
- Add deterministic validation for malformed menu hierarchy, duplicate mnemonics, invalid checked/radio groups, and shortcut conflicts.
- Add renderer projections for Meteorite and Subwayrat menu bars, context menus, toolbars, and shortcut help.
- Add replay/showcase evidence for enabled, disabled, nested, checked, radio, separator, and conflict cases.

## Impact

- **Files**: `ratcore` action registry/menu projection modules, `rat-chrome` menu adapters, Meteorite chrome/menu components, docs, interaction replay fixtures, and Cairn deltas under `action-registry`.
- **Testing**: pure projection positive/negative tests, renderer adapter tests, replay fixtures for menu navigation/activation, showcase parity evidence, and Cairn validation/gates.
