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

### Requirement: Full pointer event taxonomy
r[pointer_input_routing.full_event_taxonomy] The system MUST define renderer-neutral pointer events that represent coordinate space, coordinates, phase, button, active button state, wheel delta, click count, source, modifiers, optional capture target, and deterministic unsupported-kind diagnostics without storing DOM, Ratzilla, crossterm, or terminal backend handles.

#### Scenario: Supported mouse event variants normalize into one model
r[pointer_input_routing.full_event_taxonomy.scenario]
- GIVEN renderers report primary click, secondary/context click, middle click, double click, hover move, enter, leave, drag update, release, cancellation, and wheel movement
- WHEN adapters normalize those inputs into the shared pointer model
- THEN each supported input has an explicit phase, button or button-state, coordinate space, modifier state, route classification inputs, and no renderer-owned event object in the shared value.

#### Scenario: Unsupported pointer details fail closed
r[pointer_input_routing.full_event_taxonomy.unsupported]
- GIVEN a renderer reports a pointer source, button, phase, wheel unit, coordinate space, or click detail the shared model does not support
- WHEN normalization evaluates the input
- THEN it returns a deterministic unsupported-kind diagnostic and does not emit a routed application intent.

### Requirement: Pointer capture lifecycle
r[pointer_input_routing.pointer_capture_lifecycle] The system SHALL model pointer capture as deterministic route metadata or pure state covering capture start, captured update, release, cancel, stale captured target, disabled captured target, and hidden captured target.

#### Scenario: Captured drag routes outside original bounds
r[pointer_input_routing.pointer_capture_lifecycle.scenario]
- GIVEN a pointer down event starts capture on an enabled draggable region
- WHEN drag update and release events move outside the original region bounds while the capture target remains valid
- THEN routing preserves the captured target and emits update and commit outcomes for that target instead of selecting a background region.

#### Scenario: Stale capture fails safely
r[pointer_input_routing.pointer_capture_lifecycle.stale]
- GIVEN a captured target was removed, hidden, or disabled after capture started
- WHEN the next captured pointer update is evaluated
- THEN the router returns a deterministic stale, hidden, or disabled diagnostic and preserves the previous accepted application state.

### Requirement: Pointer route action classification
r[pointer_input_routing.route_action_classification] The system MUST classify successful pointer routes by interaction class, including activation, context menu, wheel or scroll, hover, drag start, drag update, drag commit, drag cancel, pass-through, modal capture, and no-op diagnostic outcomes.

#### Scenario: Equivalent targets can route different interaction classes
r[pointer_input_routing.route_action_classification.scenario]
- GIVEN one hit region supports activation, context menu, wheel scrolling, hover preview, and drag movement
- WHEN normalized events for click, right-click, wheel, move, drag update, release, and cancel target that region
- THEN routing returns the same target ID with distinct interaction classes so widget reducers can apply the correct pure state transition.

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

### Requirement: Iced native input adapter

r[pointer_input_routing.iced_adapter] The Iced adapter SHALL normalize required native pointer, wheel, drag/capture, button, modifier, coordinate, scale, resize, focus, and close events into shared pointer or application inputs while leaving native event lifetimes and window behavior renderer-owned.

#### Scenario: Iced coordinate conversion fails safely

r[pointer_input_routing.iced_adapter.scenario]
- GIVEN an Iced event has valid logical coordinates or invalid NaN, infinite, negative, overflowing, zero-scale, stale-target, disabled-target, unsupported-button, or impossible geometry data
- WHEN normalization and routing run
- THEN valid input MUST preserve target/action semantics and invalid input MUST return a deterministic diagnostic without unchecked casting or domain-state mutation.

### Requirement: Retained surface pointer routing

r[pointer_input_routing.retained_surface] Normalized pointer input in the showcase pilot MUST route through the immutable hit map from the last committed surface.

#### Scenario: Partial candidate hit map is never visible

r[pointer_input_routing.retained_surface.scenario]
- GIVEN a failed draw produced some candidate regions
- WHEN a pointer event arrives
- THEN routing MUST use the previous committed hit map and MUST NOT select any partial candidate target.

### Requirement: Generation-bound pointer capture

r[pointer_input_routing.retained_capture] Pointer capture MUST store a typed target and its observed surface generation, and surface replacement MUST cancel capture when that target is absent or stale.

#### Scenario: Removed drag target cannot redirect release

r[pointer_input_routing.retained_capture.scenario]
- GIVEN a target captures a drag and a later committed surface removes it
- WHEN move or release arrives
- THEN capture MUST cancel with a diagnostic and the event MUST NOT activate another region.

### Requirement: Retained hit-map validation

r[pointer_input_routing.retained_validation] Candidate hit maps MUST reject duplicate target identities, invalid bounds, invalid modal roots, and unsupported capture relationships before surface commit.

#### Scenario: Invalid candidate preserves previous routing

r[pointer_input_routing.retained_validation.scenario]
- GIVEN a candidate has duplicate targets or a modal capture region without its declared modal root
- WHEN validation runs
- THEN commit MUST fail, diagnostics MUST identify the candidate fault, and previous routing MUST remain unchanged.
