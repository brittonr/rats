# Chrome Primitives Specification Delta

## Purpose

Adds maintainable module seams for large `rat-chrome` primitives while preserving renderer behavior and public imports.

## Requirements

### Requirement: Widget module seams
r[chrome_primitives.widget_module_seams] The system MUST split large chrome primitives that combine multiple responsibilities into explicit model, navigation or reducer, layout, style, and render modules when the split exposes testable pure behavior without changing user-visible rendering.

#### Scenario: Large primitive gains clear seams
r[chrome_primitives.widget_module_seams.scenario]
- GIVEN a `rat-chrome` primitive owns state, action navigation, geometry, style defaults, and ratatui drawing in one file
- WHEN the primitive is modularized
- THEN pure model, reducer, and layout behavior move behind renderer-free module seams while ratatui `Frame` and `Buffer` usage remains in render-facing modules.

### Requirement: Menu bar module contract
r[chrome_primitives.menu_bar_module_contract] The system SHALL treat menu bar and dropdown behavior as the first chrome primitive split, with separate ownership for model construction, dropdown navigation, layout/truncation calculation, style data, and ratatui rendering.

#### Scenario: Menu bar extraction preserves behavior
r[chrome_primitives.menu_bar_module_contract.scenario]
- GIVEN an application uses the menu bar with enabled items, disabled items, separators, submenus, accelerator labels, and narrow viewports
- WHEN menu bar code is moved into responsibility-focused modules
- THEN navigation outcomes, dropdown geometry, truncation behavior, and rendered chrome match the previous behavior except for explicitly reviewed fixes.

### Requirement: Pure widget reducers
r[chrome_primitives.pure_widget_reducers] The system MUST implement chrome navigation and state transitions as deterministic helpers that take model state and actions as input and return updated state or diagnostics without reading terminal buffers or mutating renderer-owned state.

#### Scenario: Invalid chrome action fails safely
r[chrome_primitives.pure_widget_reducers.scenario]
- GIVEN a chrome reducer receives an invalid active index, an action for a disabled item, an empty menu, or a submenu traversal request with no submenu
- WHEN the reducer evaluates the action
- THEN it returns a deterministic no-op or diagnostic and leaves the previous accepted model state unchanged.

### Requirement: Pure widget layout
r[chrome_primitives.pure_widget_layout] The system SHALL compute chrome dropdown width, clipping, truncation, anchor selection, and constrained rectangles through pure deterministic layout helpers before rendering.

#### Scenario: Constrained chrome geometry is safe
r[chrome_primitives.pure_widget_layout.scenario]
- GIVEN a menu label, dropdown, tooltip, dialog, or overlay anchor is placed in a tiny or edge-adjacent rectangle
- WHEN pure layout helpers compute the chrome geometry
- THEN the helpers clamp, truncate, flip, or reject geometry deterministically without underflow or overlapping child rectangles.

### Requirement: Public API re-exports
r[chrome_primitives.public_api_reexports] The system MUST preserve existing caller-facing `rat-chrome` imports during responsibility-focused module extraction unless a separate behavior change declares and documents a public API migration.

#### Scenario: Downstream callers keep compiling
r[chrome_primitives.public_api_reexports.scenario]
- GIVEN `rat-showcase` or a downstream crate imports an existing `rat-chrome` model, style, or render helper
- WHEN the implementation moves into nested modules
- THEN the old import path continues to resolve through stable re-exports or fails only under a documented migration approved by a separate change.
