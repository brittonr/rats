# Chrome Primitives Specification Delta

## Purpose

Extends `chrome-primitives` with Meteorite desktop chrome components that preserve shared semantics while rendering through Dioxus.

## Requirements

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
