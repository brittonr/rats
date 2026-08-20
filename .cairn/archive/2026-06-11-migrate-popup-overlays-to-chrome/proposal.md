## Why

Several Subwayrat crates still implement their own popup geometry, viewport clamping, clearing, and border composition. Examples include `rat-widgets` selection/grid/tree/notification popups, `rat-leaderkey`, `rat-branches`, and `rat-streaming` search overlays. After the initial dialog migration proves `rat-chrome` can preserve behavior, the remaining overlays should converge on shared chrome primitives.

## What Changes

- Inventory all duplicated popup/overlay rendering paths in Subwayrat crates.
- Migrate overlay shells to `rat-chrome` primitives (`OverlayModel`, `ContextMenuModel`, `Tooltip`, `DialogModel`, or lower-level returned-rect helpers) while keeping each crate's content rendering and state models local.
- Add buffer tests for position, clipping, hidden-state no-ops, themed styles, and tiny viewport behavior.
- Add showcase coverage where migrated overlays are visible through existing tabs or targeted examples.

## Impact

- **Files**: likely `rat-widgets/src/{select_list.rs,grid_select.rs,tree_view.rs,notification.rs}`, `rat-leaderkey/src/render.rs`, `rat-branches/src/{switcher.rs,compare_view.rs}`, `rat-streaming/src/search_render.rs`, and tests.
- **Testing**: focused crate tests per migrated surface plus `cargo check -p rat-showcase` and `cargo test -p rat-showcase`.
- **Compatibility**: no public API breaks; existing app code keeps calling each crate's render methods.
