## Phase 1: Declarations and template

- [x] [serial] r[core_ten_headless.family_registry] Add checklist declarations for the Core 10 families referencing their owner modules; rename the tabs "pilot" wording in code and `docs/headless-component-contracts.md`.
- [x] [parallel] r[core_ten_headless.family_registry.scenario] Negative declaration tests for each missing checklist item on Docking/SplitPane.
- [x] [serial] r[core_ten_headless.thin_adapters] Extend the headless-components rail to detect adapter recomputation per family.
- [x] [parallel] r[core_ten_headless.thin_adapters.scenario] Probe Listbox adapter computing its own selection fails naming the adapter.

## Phase 2: Conformance kits per family (one family per commit)

- [x] [serial] r[core_ten_headless.conformance_kit] For Dialog/Sheet, Menu/ContextMenu/Popover, Listbox/Select/Combobox, CommandPalette, Tree, Virtualized Table/DataGrid, Docking/SplitPane, Notifications/ActivityCenter, and Date/Time/Validated Inputs: write the canonical script, check in the adapter receipt, and add or thin the Subwayrat, Meteorite, and Iced adapters.
- [x] [parallel] r[core_ten_headless.conformance_kit.scenario] RED: each missing adapter fails receipt comparison; GREEN: three-stack byte equality and shared diagnostics for malformed, stale, hidden, and disabled input.
- [ ] [serial] r[core_ten_headless.mounted] Add mounted receipts per family on the Subwayrat PTY, Meteorite exact-Chromium, and Iced offscreen paths.
- [x] [parallel] r[core_ten_headless.mounted.scenario] A family missing a mounted receipt is published `partial` with a next action.
- [x] [serial] r[core_ten_headless.iced_virtualized] Implement Iced measurement and materialization for an `iced-showcase` table fixture and its scroll receipt.
- [x] [parallel] r[core_ten_headless.iced_virtualized.scenario] 100,000-row scroll builds only the window, preserves row IDs, and records generations.

## Phase 3: Input authority (one surface per commit)

- [x] [serial] r[canonical_input_authority.single_catalog] Move descriptor defaults into catalog layers; switch `rat-starter`, `rat-showcase`, `met-showcase`, and `iced-showcase` to catalog dispatch.
- [x] [parallel] r[canonical_input_authority.single_catalog.scenario] Replay a two-stroke user rebinding of `workspace.save` in each application; the old chord is inert.
- [x] [serial] r[canonical_input_authority.local_maps] Convert `rat-tree`, `rat-showcase`, and other local `rat-keymap::Map` modes to catalog layers or delete them; keep only non-`ActionId` navigation local.
- [x] [parallel] r[canonical_input_authority.local_maps.scenario] Tree navigation stays local while rename arrives via catalog dispatch.
- [x] [serial] r[canonical_input_authority.display_projection] Derive desktop-menu accelerators, palette rows, help, and Meteorite shortcut strings from projections; remove preformatted fields.
- [x] [parallel] r[canonical_input_authority.display_projection.scenario] Shadowed binding is not displayed as active in menu or palette.
- [x] [serial] r[canonical_input_authority.leader_layer] Make leader entry a transient catalog layer in Ratcore, `rat-leaderkey`, and `met-leaderkey`.
- [x] [parallel] r[canonical_input_authority.leader_layer.scenario] Stale-generation leader selection produces no shell message.
- [x] [serial] r[canonical_input_authority.descriptor_retirement] Remove `ActionShortcut`, `with_shortcut`, the one-shortcut editor API, and `binding_catalog_from_registry_defaults` once no caller remains; add the reintroduction rail.
- [x] [parallel] r[canonical_input_authority.descriptor_retirement.scenario] Probe reintroducing a descriptor `shortcut` field fails the rail.

## Phase 4: Closeout

- [x] [serial] r[canonical_input_authority.parity] Update `docs/renderer-parity-matrix.md`, `docs/layered-key-sequence-resolution.md`, and `docs/virtualized-collections.md` to evidence-backed statuses.
- [x] [parallel] r[canonical_input_authority.parity.scenario] Assert a stack with any remaining local dispatch stays `partial` naming it.
- [ ] [serial] r[core_ten_headless.conformance_kit] Verify: `cargo test -p ratcore -p rat-keymap -p rat-tree -p rat-widgets -p rat-leaderkey -p rat-showcase -p rat-starter -p met-widgets -p met-command-palette -p met-leaderkey -p iced-widgets -p iced-showcase`, package-scoped `cargo fmt --check`, `cargo xtask check headless-components mounted-tabs-policy backend-neutral-input iced-showcase`, and the Cairn gates.
