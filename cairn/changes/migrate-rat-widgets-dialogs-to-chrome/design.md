## Context

`ConfirmDialog` and `InputDialog` currently compute fixed popup rectangles directly, clear those rectangles, build borders locally, and then draw content. That logic overlaps with `rat_chrome::DialogModel`, `DialogStyle`, and `render_dialog_frame`, which already provide centered dialog frames, optional dimming, styled borders, button focus, and returned content rects.

This change intentionally starts with the simplest widgets. Selection lists, grid selects, tree views, notifications, leader-key menus, branch switchers, and streaming search overlays have additional list-specific or position-specific behavior and should be migrated in later Cairns once the dialog migration proves the structural boundary.

## Decisions

### 1. Preserve `rat-widgets` public APIs

**Choice:** Keep `ConfirmDialog::render`, `ConfirmDialog::render_themed`, `InputDialog::render`, and `InputDialog::render_themed` signatures and existing model fields.

**Rationale:** `rat-showcase` and downstream users should not need to change call sites. `rat-chrome` is an implementation dependency for structural layout, not a public replacement for these widgets.

### 2. Use `rat-chrome` for frame geometry only

**Choice:** Use `DialogModel`/`render_dialog_frame` or `OverlayModel`/`overlay_frame` to compute and render frames, then draw widget-specific text, input values, cursor hints, and Yes/No controls in returned rects.

**Rationale:** This keeps the functional core boundary clear. `rat-chrome` owns common shell geometry; `rat-widgets` owns its domain-specific content and state transitions.

### 3. Validate behavior through buffer tests

**Choice:** Add tests that render visible, hidden, themed, selected, and tiny-area states into `TestBackend` buffers.

**Rationale:** Geometry changes are easiest to regress visually. Buffer tests exercise the imperative rendering shell while existing model methods cover pure state.

## Risks / Trade-offs

- Exact border glyph placement may change if `DialogModel` reserves title/button rows differently. Mitigation: preserve observable content, selection, visibility, and themed styles rather than relying on old duplicated geometry internals.
- Adding `rat-chrome` as a `rat-widgets` dependency tightens crate layering. Mitigation: `rat-chrome` already depends only on `ratatui`/`unicode-width` and does not depend on `rat-widgets`, so dependency direction remains acyclic.
