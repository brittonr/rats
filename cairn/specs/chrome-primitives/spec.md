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
