# Viewport Core Specification

## Purpose

Defines the `viewport-core` capability.

## Requirements

### Requirement: Shared viewport state
r[viewport_core.state] The system MUST provide renderer-neutral viewport state for cursor position, scroll offset, visible ranges, anchors, item counts, and optional selection ranges.

#### Scenario: Visible range is derived from pure inputs
r[viewport_core.state.scenario]
- GIVEN an item count, cursor position, scroll offset, and viewport extent
- WHEN the viewport core computes the visible range
- THEN it returns deterministic start and end bounds without reading renderer state or performing I/O.

### Requirement: Deterministic viewport navigation
r[viewport_core.navigation] The system MUST implement movement, paging, scroll anchoring, and selection clamping as pure deterministic transforms.

#### Scenario: Navigation clamps at boundaries
r[viewport_core.navigation.scenario]
- GIVEN viewport state at a collection boundary or with a collection that has changed size
- WHEN a movement, page, or selection update is applied
- THEN the resulting cursor, scroll offset, visible range, and selection are clamped or rejected with deterministic errors.

### Requirement: Renderer viewport adapters
r[viewport_core.adapters] The system SHALL expose adapters that let TUI and Meteorite widgets consume shared viewport outputs while preserving renderer-owned measurement and rendering.

#### Scenario: TUI and web widgets share scrolling behavior
r[viewport_core.adapters.scenario]
- GIVEN equivalent list, table, tree, or fuzzy-result data in Subwayrat and Meteorite
- WHEN each renderer uses the shared viewport core for navigation
- THEN both renderers select the same logical item, visible range, and range selection after the same logical input sequence.
