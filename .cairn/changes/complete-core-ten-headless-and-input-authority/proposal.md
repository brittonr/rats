## Why

`ratcore::headless_components` defines the shared-behavior checklist (`docs/headless-component-contracts.md`) and still calls its one fully evidenced family, tabs, a pilot. Tabs alone has the full conformance kit: a checked adapter receipt reproduced byte for byte by Subwayrat, Meteorite, and Iced, fixtures, and mounted receipts (`mounted-tabs-conformance`). Date picker, time input, tree, listbox, and menu/dialog live in `ratcore/src/headless/` but rely on delegation tests and text rails. The remaining families an application shell needs are scattered across other modules with no checklist declaration at all: `ratcore::command_palette`, `ratcore::docking`, `ratcore::notification_activity_center`, `ratcore::viewport` (virtualized collections), and `ratcore::validated_values`. In `docs/renderer-parity-matrix.md`, Iced's `collections.virtualized-projection` cell is `missing`: "the Iced tree and listbox adapters render the shared projection without viewport materialization or renderer measurements."

Key input has the same split-authority problem. `action.layered-key-sequences` is `partial` on Subwayrat, Meteorite, and Iced because legacy authorities remain beside the accepted `BindingCatalogSnapshot` (`docs/layered-key-sequence-resolution.md`): `ActionDescriptor` shortcuts (`ActionShortcut`, `with_shortcut`) and `binding_catalog_from_registry_defaults`, the one-shortcut `action/keybinding_editor.rs` API, local accelerators in `action/desktop_menu.rs` and `surface/commands.rs`, widget- and showcase-local `rat-keymap::Map` modes, Meteorite palette/menu shortcut strings, and leader-menu character dispatch. The Iced adapter "normalizes key facts but selects no bindings of its own."

## What Changes

- Declare the Core 10 headless families in `ratcore::headless_components`, each passing the eight-point contract checklist and pointing at its existing owner module rather than moving it: Tabs; Dialog/Sheet; Menu/ContextMenu/Popover; Listbox/Select/Combobox; CommandPalette; Tree; Virtualized Table/DataGrid; Docking/SplitPane; Notifications/ActivityCenter; Date/Time/Validated Inputs.
- Give every Core 10 family the tabs-grade conformance kit: canonical script, checked adapter receipt reproduced byte for byte by thin TEA adapters in Subwayrat, Meteorite, and Iced, fixtures, and mounted receipts where a mounted runtime exists.
- Close Iced's `collections.virtualized-projection` cell with an Iced-owned measurement and scroll receipt for a concrete `iced-showcase` table consumer.
- Make one accepted `BindingCatalogSnapshot` the only key-binding authority for maintained applications (`rat-showcase`, `rat-starter`, `met-showcase`, `iced-showcase`), and retire the legacy authorities listed above by clean cutover.
- Derive every displayed shortcut (menu accelerators, palette and help strings) from the `where_is_action`/`describe_key_sequence` projections.
- Represent leader-menu entry as a generation-bound transient catalog layer; the leader menu itself stays a menu interaction model.
- Update the `headless-components`, `backend-neutral-input`, and renderer parity rows to the evidence actually produced.

## Out of Scope

- A universal widget, component, reducer, or runtime trait, or code generation of adapters (rejected by `rats-component-ir`).
- Physical-key normalization changes beyond event classes a maintained consumer needs.
- Input-method composition support in Iced.
- Native accessibility runtime evidence.
- New component families beyond the Core 10.

## Impact

- **Files**: `ratcore/src/headless/` (checklist declarations, conformance kits), `ratcore/src/command_palette.rs`, `ratcore/src/docking/`, `ratcore/src/notification/`, `ratcore/src/window/`, `ratcore/src/validated/`, `ratcore/src/action/` (`registry.rs`, `assembly.rs`, `surfaces.rs`, `keybinding_editor.rs`, `desktop_menu.rs`, `key_sequence/catalog/compatibility.rs`), `ratcore/src/surface/commands.rs`; `subwayrat/crates/rat-keymap`, `rat-tree`, `rat-widgets`, `rat-leaderkey`, `rat-showcase`, `rat-starter`; `meteorite/crates/met-widgets`, `met-command-palette`, `met-leaderkey`, `met-table`, `met-docking`, `met-showcase`; `iced/crates/iced-widgets`, `iced-showcase`; `docs/headless-component-contracts.md`, `docs/layered-key-sequence-resolution.md`, `docs/renderer-parity-matrix.md`, `docs/virtualized-collections.md`.
- **Compatibility**: removes `ActionShortcut`, `with_shortcut`, the one-shortcut keybinding-editor API, and application dispatch through `rat-keymap::Map`. In-repo callers migrate in the same change; no aliases.
- **Testing**: per-family adapter receipts across three stacks, malformed/stale/hidden/disabled negatives, mounted receipts, Iced measurement and scroll receipt, catalog-only dispatch tests, rails rejecting reintroduced legacy authorities, and Cairn gates.
