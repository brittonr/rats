## Phase: Inventory and migration map

- [ ] [serial] r[popup_overlay_chrome_migration.inventory] Inventory popup rendering in `rat-widgets`, `rat-leaderkey`, `rat-branches`, and `rat-streaming`, including current size, anchor, visibility, clear, border, and content behavior.
- [ ] [serial] r[popup_overlay_chrome_migration.staged_migration] Split the inventory into independently testable migration slices and record the validation command for each slice.

## Phase: rat-widgets overlay surfaces

- [ ] [serial] r[popup_overlay_chrome_migration.overlay_behavior] Migrate `SelectList`, `GridSelect`, and `TreeView` popup shells to `rat-chrome` while preserving local list/grid/tree content rendering.
- [ ] [serial] r[popup_overlay_chrome_migration.overlay_behavior] Migrate `Notification` toast placement to `rat-chrome` overlay geometry or document any missing toast-specific chrome helper.
- [ ] [parallel] r[popup_overlay_chrome_migration.tests] Add positive buffer tests for each migrated `rat-widgets` popup surface.
- [ ] [parallel] r[popup_overlay_chrome_migration.tests] Add negative tests for hidden state, tiny viewport, overflow anchor, and empty content cases.

## Phase: command and branch overlays

- [ ] [serial] r[popup_overlay_chrome_migration.api_preservation] Migrate `rat-leaderkey` popup framing to `rat-chrome` without changing `LeaderMenu::render` call sites.
- [ ] [serial] r[popup_overlay_chrome_migration.api_preservation] Migrate `rat-branches` switcher and compare-view overlay framing to `rat-chrome` without changing public render APIs.
- [ ] [parallel] r[popup_overlay_chrome_migration.tests] Add positive tests for leader-key and branch overlay visible states.
- [ ] [parallel] r[popup_overlay_chrome_migration.tests] Add negative tests for hidden state, constrained areas, and oversized content.

## Phase: streaming search overlay

- [ ] [serial] r[popup_overlay_chrome_migration.overlay_behavior] Migrate `rat-streaming` search popup shell to `rat-chrome` while preserving mode labels and search content rendering.
- [ ] [parallel] r[popup_overlay_chrome_migration.tests] Add positive and negative tests for search popup placement, clearing, empty search text, and tiny viewports.

## Phase: Validation and showcase compatibility

- [ ] [serial] r[popup_overlay_chrome_migration.api_preservation] Verify all migrated public render call sites still compile through `cargo check -p rat-showcase`.
- [ ] [serial] r[popup_overlay_chrome_migration.tests] Run focused tests for each migrated crate.
- [ ] [serial] r[popup_overlay_chrome_migration.tests] Run `cargo test -p rat-showcase` to catch export and integration regressions.
