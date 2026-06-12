## Why

`rat-widgets` still contains hand-rolled popup centering, `Clear` calls, and `Block` frame composition in dialog-like widgets even though `rat-chrome` now owns reusable dialog and overlay primitives. Migrating the simplest `rat-widgets` dialogs first dogfoods `rat-chrome`, removes duplicated geometry, and proves the new API can preserve existing public behavior before broader popup migrations.

## What Changes

- Refactor `ConfirmDialog` and `InputDialog` rendering to use `rat-chrome` dialog or overlay frame primitives for popup placement, clearing, borders, and content regions.
- Keep existing `rat-widgets` public constructors, fields, key handling, and themed rendering methods compatible.
- Add focused buffer tests that compare core visual behavior for visible, hidden, themed, selected, and tiny-area states.
- Keep message/input/button rendering in `rat-widgets`; `rat-chrome` supplies only the structural frame and content rects.

## Impact

- **Files**: `subwayrat/crates/rat-widgets/src/confirm.rs`, `subwayrat/crates/rat-widgets/src/input.rs`, `subwayrat/crates/rat-widgets/Cargo.toml`, related tests, and `rat-showcase` if rendering calls need compatibility adjustments.
- **Testing**: run `cargo test -p rat-widgets`, `cargo check -p rat-showcase`, and `cargo test -p rat-showcase` after migration.
- **Compatibility**: no breaking API changes for existing `rat-widgets` consumers.
