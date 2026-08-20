# Meteorite Consumer Controls Specification

## Purpose

Defines the `meteorite-consumer-controls` capability.

## Requirements

### Requirement: Downstream-compatible Meteorite controls [r[meteorite_consumer_controls.compatibility]]

Meteorite controls MUST expose optional renderer properties and callbacks that let downstream adapters preserve accessible labels and form-event contracts without importing the primitive backend. Meteorite MUST NOT infer downstream validation, command, authorization, persistence, or effect meaning from these callbacks.

#### Scenario: Existing defaults remain compatible [r[meteorite_consumer_controls.compatibility.scenario.defaults]]

- GIVEN an existing consumer constructs a Meteorite button, text input, or textarea without the new properties
- WHEN the component renders
- THEN the new properties SHALL use inert defaults
- AND existing visible labels, values, disabled state, and current callbacks SHALL remain compatible

#### Scenario: Button preserves an accessible label [r[meteorite_consumer_controls.compatibility.scenario.button]]

- GIVEN a downstream adapter supplies a non-empty accessible label
- WHEN Meteorite renders the button
- THEN the button SHALL expose that label on the owned DOM element
- AND an absent or empty label SHALL not fabricate application meaning

#### Scenario: Text input preserves generic form events [r[meteorite_consumer_controls.compatibility.scenario.input]]

- GIVEN a downstream adapter supplies read-only, required, change, focus, blur, or key-event properties
- WHEN Meteorite renders or receives the matching DOM event
- THEN the owned input SHALL preserve the supplied property or invoke only the matching optional callback
- AND Meteorite SHALL not validate the value or execute an application command

#### Scenario: Textarea preserves change events [r[meteorite_consumer_controls.compatibility.scenario.textarea]]

- GIVEN a downstream adapter supplies a change callback for a textarea
- WHEN the owned textarea receives a change event
- THEN Meteorite SHALL report the current string value to that callback
- AND existing input, focus, and blur callbacks SHALL remain distinct

#### Scenario: Invalid and disabled paths remain inert [r[meteorite_consumer_controls.compatibility.scenario.negative]]

- GIVEN an accessible label is empty, a callback is absent, or a control is disabled
- WHEN Meteorite evaluates the compatibility property or event path
- THEN it SHALL omit the empty label, avoid the absent callback, and preserve disabled event rejection
- AND it SHALL not panic or report an application effect

#### Scenario: Compatibility evidence is bounded [r[meteorite_consumer_controls.compatibility.scenario.verification]]

- GIVEN focused component tests and source checks pass
- WHEN the change is reviewed
- THEN evidence SHALL identify the exact Meteorite controls and Dioxus target scope
- AND it SHALL not claim Seaglass behavior, downstream authority correctness, browser parity, or release readiness
