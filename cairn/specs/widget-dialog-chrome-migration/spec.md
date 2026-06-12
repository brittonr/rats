# Widget Dialog Chrome Migration Specification

## Purpose

Defines the `widget-dialog-chrome-migration` capability.

## Requirements

### Requirement: Dialog widget API compatibility
r[widget_dialog_chrome_migration.compat] The system MUST migrate `rat-widgets` dialog rendering to `rat-chrome` without breaking existing public `ConfirmDialog` and `InputDialog` constructors, fields, render method signatures, visibility behavior, or showcase call sites.

#### Scenario: Existing dialog call sites still compile
r[widget_dialog_chrome_migration.compat.scenario]
- GIVEN existing `rat-showcase` code calls `ConfirmDialog::render_themed` and `InputDialog::render_themed`
- WHEN the dialogs are migrated to use `rat-chrome` internally
- THEN `cargo check -p rat-showcase` succeeds without call-site changes.

### Requirement: Shared chrome-backed layout
r[widget_dialog_chrome_migration.layout] The system SHALL use `rat-chrome` frame or dialog primitives for dialog centering, clearing, borders, and returned content rectangles while keeping widget-specific text and controls in `rat-widgets`.

#### Scenario: Dialog frame returns a content area
r[widget_dialog_chrome_migration.layout.scenario]
- GIVEN a visible dialog is rendered into a viewport
- WHEN the dialog computes its popup geometry
- THEN centering, clearing, border drawing, and content rect calculation come from `rat-chrome`, and widget-specific message/input rendering occurs inside the returned rects.

### Requirement: Theme preservation
r[widget_dialog_chrome_migration.theming] The system MUST preserve default and themed visual semantics for confirm and input dialogs, including focused borders, warning/error/success colors, disabled or muted text, and selected button emphasis.

#### Scenario: Themed confirm selection remains visible
r[widget_dialog_chrome_migration.theming.scenario]
- GIVEN a themed `ConfirmDialog` has the Yes button selected
- WHEN it renders through the migrated chrome-backed path
- THEN the Yes button uses the theme success emphasis, the No button uses muted styling, and the dialog border uses the warning color.

### Requirement: Dialog migration regression tests
r[widget_dialog_chrome_migration.tests] The system MUST include positive and negative tests for migrated dialog rendering, covering visible dialogs, hidden dialogs, themed rendering, selected controls, empty input values, and constrained terminal areas.

#### Scenario: Hidden dialog is a no-op
r[widget_dialog_chrome_migration.tests.scenario]
- GIVEN a dialog model has `visible` set to false
- WHEN the dialog render method is called
- THEN the target buffer remains unchanged and no panic occurs.
