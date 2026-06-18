## Phase 1: Inventory and first slice

- [ ] [serial] r[popup_overlay_chrome_migration.shared_shell_rollout.scenario] Build or refresh the popup inventory with owner crate, visibility, anchoring, size policy, clearing, style, content ownership, and first-slice priority.
- [ ] [serial] r[popup_overlay_chrome_migration.shared_shell_rollout] Select the first independently testable popup-owning crate or closely related behavior group for migration.
- [ ] [parallel] r[popup_overlay_chrome_migration.regression_matrix] Capture current rendering expectations for visible, hidden, empty, themed, tiny, constrained, and overflow cases where applicable.

## Phase 2: Shared shell migration

- [ ] [serial] r[popup_overlay_chrome_migration.shared_shell_rollout] Route the selected popup shell geometry, clearing, chrome, and content rectangle through `rat-chrome` while preserving public APIs.
- [ ] [parallel] r[popup_overlay_chrome_migration.regression_matrix] Add positive regression tests for visible/themed/content rendering and negative tests for hidden no-op, empty content, tiny viewport, and overflow placement.
- [ ] [parallel] r[popup_overlay_chrome_migration.shared_shell_rollout.scenario] Verify `rat-showcase` call sites continue to compile without migration-specific call-site changes.

## Phase 3: Verification and archive

- [ ] [serial] r[popup_overlay_chrome_migration.regression_matrix.scenario] Verify missing regression matrix rows block claiming the migrated surface complete.
- [ ] [parallel] r[popup_overlay_chrome_migration.shared_shell_rollout.scenario] Run focused checks for `rat-chrome`, the migrated crate, and `rat-showcase`.
- [ ] [serial] r[popup_overlay_chrome_migration.shared_shell_rollout] Sync accepted spec updates, archive the change, and commit the completed work.
