# Ratzilla Browser Input and Lifecycle Specification Delta

## Purpose

Defines measured browser geometry, truthful extended input capabilities, and finite mount lifecycle for the Subwayrat Ratzilla shell.

## ADDED Requirements

### Requirement: Measured browser geometry

r[subwayrat_web_renderer.measured_browser_geometry] Runtime pointer and resize routing MUST use bounded host/grid/cell measurements supplied by the mounted browser backend with an explicit current generation and MUST NOT authorize hit testing from fixed showcase constants or stale geometry.

#### Scenario: Stale or impossible geometry rejects input

r[subwayrat_web_renderer.measured_browser_geometry.scenario]
- GIVEN the host is detached or zero-sized, conversion is non-finite or overflowing, the coordinate is outside the accepted grid, or the measurement generation differs from the visible frame
- WHEN pointer or resize input is normalized
- THEN it MUST produce a deterministic diagnostic, emit no accepted route, and preserve prior widget/capture state.

### Requirement: Exact browser input capability inventory

r[subwayrat_web_renderer.browser_input_capabilities] The Ratzilla shell MUST classify keyboard, pointer, wheel, drag/capture, modifier, touch, focus, composition/text, repeat, and location capabilities for the exact selected backend and browser evidence scope as complete, partial, unsupported, or blocked with reason and next action.

#### Scenario: Fallback evidence cannot promote runtime capability

r[subwayrat_web_renderer.browser_input_capabilities.scenario]
- GIVEN a capability is represented by Ratcore and passes pure or simulated adapter tests but is not exposed and exercised by the mounted browser adapter
- WHEN capability status is generated
- THEN it MUST remain partial, unsupported, or blocked and MUST NOT be marked complete from taxonomy support alone.

### Requirement: Single-owner extended browser input

r[subwayrat_web_renderer.extended_browser_input] Each physical browser input MUST have exactly one shell normalization owner; the shell MAY use Ratzilla events or narrowly target-gated DOM facts for missing capabilities, but MUST NOT duplicate dispatch, retain raw events in shared state, or guess unavailable fields.

#### Scenario: Extended facts route once or fail explicitly

r[subwayrat_web_renderer.extended_browser_input.scenario]
- GIVEN a wheel, drag/capture, Meta-modified pointer, touch, focus, composition, repeat, or unknown browser event occurs
- WHEN the selected adapter owns that capability
- THEN it MUST emit at most one normalized shared outcome using copied plain facts, or one deterministic unsupported/rejected diagnostic, and event delivery alone MUST NOT fabricate accepted state.

### Requirement: Finite Ratzilla browser lifecycle

r[subwayrat_web_renderer.browser_lifecycle] A mounted Ratzilla shell MUST have one idempotent lifecycle owner for terminal/backend state, host association, measurement observers, event listeners, redraw registration, pointer capture, and cleanup.

#### Scenario: Unmount releases browser resources exactly once

r[subwayrat_web_renderer.browser_lifecycle.scenario]
- GIVEN a surface is mounted, partially mounted, actively captured, detached, or already unmounted
- WHEN cleanup runs or a post-unmount callback arrives
- THEN owned listeners, observers, redraw work, capture, and mount registration MUST be released at most once, later input MUST not mutate state, and failures MUST return bounded diagnostics without panic.

### Requirement: Extended mounted input evidence

r[subwayrat_web_renderer.extended_input_evidence] The web renderer SHOULD publish direct mounted evidence for measured resize and each capability marked complete, including accepted state/route outcomes and required negative cases; unavailable capabilities MUST remain explicitly non-passing.

#### Scenario: Browser event synthesis is not sufficient

r[subwayrat_web_renderer.extended_input_evidence.scenario]
- GIVEN a harness dispatches an event but observes stale geometry, duplicate routes, no accepted transition, leaked listeners, or only a pure fallback result
- WHEN runtime evidence is evaluated
- THEN the affected scenario MUST fail or remain partial and MUST NOT be counted as mounted capability support.

### Requirement: Extended input verification

r[subwayrat_web_renderer.extended_input_verification] Validation MUST cover pure normalization, target dependency boundaries, exact WASM link/bundle, mounted browser scenarios, repeated lifecycle cleanup, capability/parity freshness, native regressions, and missing-tool/failure seeds.

#### Scenario: Bounded browser input claim

r[subwayrat_web_renderer.extended_input_verification.scenario]
- GIVEN every admitted scenario passes in one exact browser/backend
- WHEN closeout is published
- THEN support MUST remain bounded to the measured adapter and tested capabilities and MUST NOT imply universal layouts, IME correctness, all touch/pen gestures, global shortcuts, accessibility delivery, pixel parity, other browsers, or downstream support.
