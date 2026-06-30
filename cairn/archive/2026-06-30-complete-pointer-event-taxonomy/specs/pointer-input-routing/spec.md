# Pointer Input Routing Specification Delta

## Purpose

Extends pointer input routing from primary click-oriented hit testing into a complete renderer-neutral mouse/pointer event vocabulary.

## Requirements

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
