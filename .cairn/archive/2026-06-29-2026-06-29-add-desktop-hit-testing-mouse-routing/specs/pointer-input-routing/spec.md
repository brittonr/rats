# Pointer Input Routing Specification

## Purpose

Defines the `pointer-input-routing` capability for deterministic desktop hit testing and mouse/pointer route selection across Meteorite and Subwayrat.

## Requirements

### Requirement: Pointer event model
r[pointer_input_routing.pointer_event_model] The system MUST define renderer-neutral pointer events with explicit coordinates, button, modifier, phase, source, and unsupported-kind diagnostics without storing DOM event objects or terminal backend handles.

#### Scenario: Unsupported pointer kind is reported
r[pointer_input_routing.pointer_event_model.scenario]
- GIVEN a renderer receives a pointer event kind that the shared router does not support
- WHEN the adapter normalizes the event
- THEN it returns a deterministic unsupported-kind diagnostic and does not emit a routed application intent.

### Requirement: Immutable hit maps
r[pointer_input_routing.hit_maps] The system MUST represent hit-testable regions as immutable hit maps with target IDs, bounds, z-order, enabled state, visibility, capture policy, pass-through policy, action metadata, and diagnostic metadata.

#### Scenario: Overlapping hit regions choose top enabled target
r[pointer_input_routing.hit_maps.scenario]
- GIVEN multiple visible hit regions overlap a pointer coordinate and some regions are disabled or pass-through
- WHEN hit testing evaluates the map
- THEN it selects the highest-priority enabled capturing target or reports a deterministic no-target diagnostic.

### Requirement: Pure route selection
r[pointer_input_routing.route_selection] The system SHALL select pointer routes through pure deterministic functions that consume a normalized pointer event and hit map and return a typed route outcome or diagnostic without mutating application state.

#### Scenario: Modal overlay captures background click
r[pointer_input_routing.route_selection.scenario]
- GIVEN a modal overlay hit map covers a background panel and the pointer event lands on the background area
- WHEN route selection runs
- THEN it returns the overlay's capture or dismiss route according to policy and does not route the event to the background panel.

### Requirement: Renderer event adapters
r[pointer_input_routing.renderer_adapters] The system SHOULD provide Meteorite and Subwayrat adapters that normalize DOM pointer events and terminal mouse events into shared pointer events and route outcomes while leaving platform event lifetimes renderer-owned.

#### Scenario: Web and terminal clicks route equivalently
r[pointer_input_routing.renderer_adapters.scenario]
- GIVEN Meteorite and Subwayrat adapters describe equivalent hit maps for a toolbar button
- WHEN each renderer receives an equivalent primary-button click
- THEN both adapters produce the same shared route target, action ID, and diagnostic state.
