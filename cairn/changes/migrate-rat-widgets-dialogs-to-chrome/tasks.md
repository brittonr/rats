## Phase: Baseline and dependency wiring

- [ ] [serial] r[widget_dialog_chrome_migration.compat] Run `cargo test -p rat-widgets` before edits and record any pre-existing failures.
- [ ] [serial] r[widget_dialog_chrome_migration.compat] Add `rat-chrome` as a path dependency for `rat-widgets` without introducing a dependency cycle.

## Phase: Confirm dialog migration

- [ ] [serial] r[widget_dialog_chrome_migration.layout] Refactor `ConfirmDialog::render` and `ConfirmDialog::render_themed` to use a `rat-chrome` frame primitive for centering, clearing, border rendering, and content rect computation.
- [ ] [parallel] r[widget_dialog_chrome_migration.theming] Preserve default and themed Yes/No button colors, selected-button emphasis, warning border color, and hidden-dialog no-op behavior.
- [ ] [parallel] r[widget_dialog_chrome_migration.tests] Add positive tests for visible confirm rendering and selected-button styling.
- [ ] [parallel] r[widget_dialog_chrome_migration.tests] Add negative tests for hidden dialogs and tiny areas that must not panic or corrupt outside cells.

## Phase: Input dialog migration

- [ ] [serial] r[widget_dialog_chrome_migration.layout] Refactor `InputDialog::render` and `InputDialog::render_themed` to use a `rat-chrome` frame primitive for popup structure and returned input/content rects.
- [ ] [parallel] r[widget_dialog_chrome_migration.theming] Preserve themed title, border, text, input value, and empty-value rendering behavior.
- [ ] [parallel] r[widget_dialog_chrome_migration.tests] Add positive tests for visible input dialog rendering and themed styling.
- [ ] [parallel] r[widget_dialog_chrome_migration.tests] Add negative tests for hidden dialogs, empty input values, and constrained areas.

## Phase: Validation and showcase compatibility

- [ ] [serial] r[widget_dialog_chrome_migration.compat] Verify `cargo test -p rat-widgets` passes after migration.
- [ ] [serial] r[widget_dialog_chrome_migration.compat] Verify `cargo check -p rat-showcase` passes without changing existing showcase call sites.
- [ ] [serial] r[widget_dialog_chrome_migration.compat] Verify `cargo test -p rat-showcase` passes.
