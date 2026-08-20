# Application Runtime Specification Delta

## Purpose

Defines a private Subwayrat showcase pilot that retains generation-bound interaction facts from the last successful draw.

## ADDED Requirements

### Requirement: Renderer-owned retained interaction surface

r[application_runtime.retained_surface] The showcase shell MUST define a bounded interaction surface with generation, viewport, immutable hit map, focus projection, modal projection, and diagnostics only.

#### Scenario: Surface does not become application state

r[application_runtime.retained_surface.scenario]
- GIVEN a candidate draw contains components, callbacks, payloads, effects, or terminal handles
- WHEN surface construction selects retained facts
- THEN only typed renderer facts MUST enter the surface and all authoritative or executable values MUST remain outside it.

### Requirement: Atomic surface commit

r[application_runtime.retained_surface_commit] The shell MUST commit a candidate surface only after its draw and surface validation succeed.

#### Scenario: Failed draw keeps the last good surface

r[application_runtime.retained_surface_commit.scenario]
- GIVEN a previous surface is committed and a later draw builds partial candidate geometry before failure
- WHEN control returns from the failed draw
- THEN the previous surface MUST remain routable and no candidate region MUST receive input.

### Requirement: Defined pre-surface input behavior

r[application_runtime.retained_surface_initial] Input before the first successful draw MUST return a typed ignored or unavailable result without selecting a target.

#### Scenario: Startup key or pointer event is harmless

r[application_runtime.retained_surface_initial.scenario]
- GIVEN the application has no committed surface
- WHEN normalized input arrives
- THEN routing MUST produce no application intent, command, callback, or effect.

### Requirement: Generation-bound routed proposals

r[application_runtime.retained_surface_generation] Every routed proposal MUST include the observed surface generation and typed target facts needed for current validation.

#### Scenario: Old geometry cannot act after replacement

r[application_runtime.retained_surface_generation.scenario]
- GIVEN an event routes through generation 4 and generation 5 replaces or removes its target
- WHEN the application evaluates the proposal
- THEN stale generation or identity MUST produce a diagnostic and no accepted application message or effect.

### Requirement: Current authority revalidation

r[application_runtime.retained_surface_authority] The application MUST revalidate current action, context, target, revision, capability, and authorization after geometric routing.

#### Scenario: Visible enabled state does not override current disabled state

r[application_runtime.retained_surface_authority.scenario]
- GIVEN the last frame displayed an enabled target and current accepted state disables it before redraw
- WHEN old surface geometry routes an activation
- THEN current validation MUST reject the proposal and MUST NOT execute an effect.

### Requirement: One-pass private pilot boundary

r[application_runtime.retained_surface_boundary] The pilot MUST remain private to `rat-showcase`, use the existing draw pass, and add no universal component trait, retained callback tree, or shared executor.

#### Scenario: Pilot evidence cannot promote a runtime

r[application_runtime.retained_surface_boundary.scenario]
- GIVEN showcase routing and failure tests pass
- WHEN architecture status is reported
- THEN the result MUST remain a private renderer pilot without Ratcore geometry or a public Subwayrat component runtime.

### Requirement: Retained surface source adoption and verification

r[application_runtime.retained_surface_verification] The change MUST record source adoption and provide startup, commit, failure, generation, authority, modal, capture, resize, boundary, and focused-package evidence.

#### Scenario: Successful routing does not prove effect authority

r[application_runtime.retained_surface_verification.scenario]
- GIVEN a hit map routes every test event to the expected target
- WHEN completion is evaluated
- THEN stale generation and current authorization rejection tests MUST also pass before the pilot is complete.
