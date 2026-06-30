# Pointer Input Routing Specification Delta

## Purpose

Adds renderer adapter requirements that normalize terminal, Ratzilla, and DOM mouse events into shared pointer routing outcomes.

## Requirements

### Requirement: Subwayrat crossterm mouse adapter
r[pointer_input_routing.subwayrat_crossterm_adapter] The system SHALL provide a Subwayrat adapter that normalizes crossterm mouse events into shared pointer events for supported down, up, drag, move, wheel or scroll, button, modifier, coordinate, and capture metadata, and SHALL return deterministic diagnostics for unsupported terminal variants.

#### Scenario: Native terminal mouse event routes through shared hit maps
r[pointer_input_routing.subwayrat_crossterm_adapter.scenario]
- GIVEN a Subwayrat terminal shell receives supported crossterm mouse down, drag, release, move, and scroll events over a rendered hit map
- WHEN the adapter normalizes and routes those events
- THEN it emits shared pointer route outcomes with target IDs, interaction classes, coordinates, modifiers, and diagnostics equivalent to the shared core contract.

#### Scenario: Unsupported terminal mouse capability is visible
r[pointer_input_routing.subwayrat_crossterm_adapter.unsupported]
- GIVEN the terminal backend omits a drag, hover, horizontal-scroll, or nonprimary-button capability required by a surface
- WHEN the adapter evaluates that path
- THEN it records an explicit unsupported-capability diagnostic instead of silently treating the surface as fully mouse-supported.

### Requirement: Ratzilla mouse adapter
r[pointer_input_routing.ratzilla_mouse_adapter] The system SHALL normalize Ratzilla mouse events into shared pointer events for supported button down, button up, single click, double click, movement, entered, exited, coordinates, buttons, and modifiers, and SHALL return deterministic diagnostics for unidentified or unsupported event kinds.

#### Scenario: Ratzilla movement is not collapsed to unknown button
r[pointer_input_routing.ratzilla_mouse_adapter.scenario]
- GIVEN the Ratzilla web shell receives movement, enter, exit, button, single-click, or double-click events
- WHEN the adapter evaluates the event
- THEN supported movement and hover events become shared move, enter, or leave pointer outcomes, and unsupported events produce deterministic diagnostics without widget mutation.

### Requirement: Meteorite DOM pointer adapter
r[pointer_input_routing.meteorite_dom_pointer_adapter] The system SHOULD provide Meteorite adapter helpers that normalize DOM pointer, mouse, wheel, context-menu, and drag-related events into shared pointer events while keeping browser event lifetimes, bubbling, capture, and prevent-default behavior renderer-owned.

#### Scenario: DOM event handler emits shared pointer route
r[pointer_input_routing.meteorite_dom_pointer_adapter.scenario]
- GIVEN a Meteorite component receives a DOM click, context-menu, hover, wheel, or drag-related event for a shared hit region
- WHEN the adapter extracts normalized fields and routes through the shared hit map
- THEN the component receives a shared route outcome or diagnostic and the shared core never stores the DOM event object.

### Requirement: Renderer hit-map wiring
r[pointer_input_routing.renderer_hit_map_wiring] The system MUST derive renderer hit maps for mouse-interactive surfaces from the same deterministic geometry or projection outputs used to render those surfaces, including chrome, menus, overlays, tabs, docking affordances, scroll regions, data rows, tree rows, command rows, spreadsheet cells, and disabled or hidden regions.

#### Scenario: Rendered geometry and hit map agree
r[pointer_input_routing.renderer_hit_map_wiring.scenario]
- GIVEN a renderer draws overlapping enabled, disabled, hidden, modal, and pass-through regions
- WHEN pointer routing evaluates coordinates produced from that rendered geometry
- THEN the selected target, diagnostic, and pass-through or modal behavior match the visible surface ordering without duplicating divergent geometry constants.
