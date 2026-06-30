# Chrome Primitives Specification

## Purpose

Defines the `chrome-primitives` capability.

## Requirements

### Requirement: Structural chrome models
r[chrome_primitives.models] The system MUST provide pure state models for OS-style TUI chrome, including title bars, menu bars, context menus, toolbars, status bars, breadcrumbs, tooltips, split panes, and dialog frames.

#### Scenario: Chrome state transitions are renderer-neutral
r[chrome_primitives.models.scenario]
- GIVEN a chrome model with focusable items, disabled entries, separators, or action buttons
- WHEN navigation or activation is applied
- THEN the model returns deterministic focus and activation outcomes without reading terminal buffers.

### Requirement: Chrome geometry calculations
r[chrome_primitives.geometry] The system MUST compute chrome geometry, clipping, truncation, overlay placement, and split regions through pure deterministic helpers.

#### Scenario: Constrained geometry fails safely
r[chrome_primitives.geometry.scenario]
- GIVEN a viewport too small for the requested chrome layout or a popup anchor near an edge
- WHEN geometry is computed
- THEN regions are clamped, flipped, truncated, or rejected with deterministic outcomes that avoid underflow and overlapping child rectangles.

### Requirement: Ratatui chrome rendering
r[chrome_primitives.rendering] The system SHALL render the chrome primitives with ratatui while keeping event handling and application content ownership outside the rendering shell.

#### Scenario: Chrome renders around caller-owned content
r[chrome_primitives.rendering.scenario]
- GIVEN an application renders a dialog frame, split pane, menu, or toolbar
- WHEN `rat-chrome` renders the structural chrome
- THEN it returns the caller-owned content regions and draws only the chrome elements assigned to the primitive.

### Requirement: Chrome composition showcase
r[chrome_primitives.composition] The system SHOULD include examples that compose `rat-chrome` primitives into an IDE or OS-like TUI shell.

#### Scenario: Showcase demonstrates integrated chrome
r[chrome_primitives.composition.scenario]
- GIVEN the Subwayrat showcase runs the chrome example
- WHEN the operator opens menus, changes focus, shows a dialog, and resizes split panes
- THEN the example demonstrates reusable chrome primitives without bespoke application-specific popup code.

### Requirement: Meteorite chrome models
r[chrome_primitives.meteorite_chrome_models] The system MUST provide Meteorite-facing pure models for title bars, menu bars, dropdown menus, toolbars, status bars, breadcrumbs, overlay frames, and dialog frames, including labels, disabled states, separators, active items, truncation decisions, and diagnostics without storing DOM nodes or browser handles.

#### Scenario: Model rejects malformed chrome data
r[chrome_primitives.meteorite_chrome_models.scenario]
- GIVEN a chrome model contains empty action labels, duplicate item IDs, disabled active controls, or a container too small for requested content
- WHEN the Meteorite chrome adapter validates the model
- THEN it returns deterministic diagnostics and a safe renderable fallback without reading browser state.

### Requirement: Meteorite chrome components
r[chrome_primitives.meteorite_chrome_components] The system SHALL render Meteorite title bar, menu bar, toolbar, status bar, breadcrumb, overlay frame, and dialog frame components from the pure chrome models while keeping caller-owned body content outside the chrome renderer.

#### Scenario: Component emits typed intent without mutating state
r[chrome_primitives.meteorite_chrome_components.scenario]
- GIVEN a user activates a menu item or toolbar button in a Meteorite chrome component
- WHEN the component handles the UI event
- THEN it emits the associated typed intent or action ID and does not mutate shared chrome or application state directly.

### Requirement: Meteorite chrome showcase
r[chrome_primitives.meteorite_chrome_showcase] The system SHOULD include `met-showcase` coverage for normal, disabled, truncated, tiny, overflow, and diagnostic Meteorite chrome states.

#### Scenario: Showcase demonstrates desktop chrome parity
r[chrome_primitives.meteorite_chrome_showcase.scenario]
- GIVEN `met-showcase` renders the Meteorite chrome demo
- WHEN the demo displays title bars, menus, toolbars, status bars, breadcrumbs, overlays, and dialog frames
- THEN it shows shared labels, action IDs, disabled states, truncation diagnostics, and caller-owned content slots in a way that can be compared to Subwayrat chrome evidence.

### Requirement: Meteorite overlay semantics evidence
r[chrome_primitives.meteorite_overlay_semantics] The system MUST maintain deterministic evidence that classifies Meteorite overlay surfaces as shared chrome frame, web-native primitive, or renderer-owned adapter, including each surface's owner, evidence source, reason for non-shared ownership when applicable, next action, and shared chrome kind where applicable.

#### Scenario: Shared and web-native overlays are distinguished
r[chrome_primitives.meteorite_overlay_semantics.scenario]
- GIVEN a Meteorite overlay surface renders through a shared desktop chrome frame and another Meteorite overlay surface relies on browser-native overlay behavior
- WHEN overlay semantics evidence is validated
- THEN the shared surface names `OverlayFrame` or `DialogFrame` as its shared chrome kind, while the browser-native surface names its renderer-owned reason and evidence source.

### Requirement: Meteorite overlay semantics validation
r[chrome_primitives.meteorite_overlay_semantics.validation] The system MUST reject Meteorite overlay semantics evidence entries with empty surface IDs, duplicate surface IDs, empty owners, missing evidence, missing next actions, shared rows without `OverlayFrame` or `DialogFrame`, web-native or renderer-owned rows without reasons, or non-shared rows that incorrectly claim a shared chrome kind.

#### Scenario: Malformed overlay evidence fails deterministically
r[chrome_primitives.meteorite_overlay_semantics.validation.scenario]
- GIVEN a Meteorite overlay evidence entry omits its evidence source, marks a web-native primitive without a reason, or marks a shared surface with a title-bar chrome kind
- WHEN the evidence validator runs
- THEN it returns deterministic diagnostics naming the affected surface and invalid field.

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
