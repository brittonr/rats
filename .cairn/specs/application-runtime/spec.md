# Application Runtime Specification

## Purpose

Defines the shared typed application runtime boundary: message update logic,
renderer-owned runtime shells, declarative effect execution, redraw
invalidation, and retained interaction surfaces.

## Requirements

### Requirement: Typed application update boundary

r[application_runtime.typed_update] Shared application behavior MUST be expressible through typed messages and explicit update logic over authoritative domain state, and an update MUST expose accepted state changes, declarative effects, deterministic diagnostics, and logical invalidation without performing renderer, terminal, process, filesystem, clock, network, or async-runtime effects inside the pure boundary.

#### Scenario: Message transition is testable without a renderer

r[application_runtime.typed_update.scenario]
- GIVEN explicit authoritative state and a typed application message
- WHEN update logic handles the message
- THEN it MUST deterministically accept or preserve state, return effect requests and diagnostics, and classify invalidation without opening a terminal, mounting a DOM node, reading ambient input, or executing the effect.

### Requirement: Renderer-owned application runtime

r[application_runtime.subwayrat_runtime] A Subwayrat application runtime MUST own terminal lifecycle and physical event collection, normalize backend events before application update logic, and provide one controlled path for input, resize, timer, subscription, and effect-completion messages.

#### Scenario: Runtime sources do not compete

r[application_runtime.subwayrat_runtime.scenario]
- GIVEN terminal input, timer work, and application subscriptions are active
- WHEN events become ready concurrently
- THEN one runtime owner MUST deliver each accepted event through the typed message boundary, preserve resize and mouse behavior, and MUST NOT create competing readers for the same terminal source.

### Requirement: Declarative effect execution

r[application_runtime.effect_execution] Shell-owned tasks and subscriptions MUST have stable ownership and MUST return completion, failure, cancellation, replacement, or source-closure outcomes through typed messages or deterministic diagnostics instead of mutating authoritative state out of band.

#### Scenario: Replaced or failed work terminates safely

r[application_runtime.effect_execution.scenario]
- GIVEN keyed work is replaced, cancelled, fails, closes its source, encounters bounded-channel pressure, or remains active during quit
- WHEN the runtime processes the condition
- THEN it MUST follow a documented cancellation or drain policy, preserve unrelated accepted state, return a typed outcome where applicable, and avoid panic or an orphaned state mutation.

### Requirement: Explicit redraw invalidation

r[application_runtime.invalidation] Application updates MUST distinguish no redraw, immediate redraw, and continuing timer or animation work while keeping wall-clock waiting in the renderer shell and supplying elapsed time explicitly to pure animation logic.

#### Scenario: Runtime draws only for a reason

r[application_runtime.invalidation.scenario]
- GIVEN ignored input, accepted state changes, resize events, active animation, and completed animation
- WHEN the runtime evaluates invalidation
- THEN ignored input MUST NOT force a draw, accepted changes and resize MUST redraw, active animation MUST request its next bounded frame, and completed or reduced-motion animation MUST stop periodic redraw.

### Requirement: Idempotent terminal lifecycle guard

r[application_runtime.lifecycle_guard] The Subwayrat app shell MUST track acquired terminal capabilities and attempt idempotent restoration on normal return, early error, and panic where practical, including raw mode, alternate screen, cursor state, and mouse capture.

#### Scenario: Partial setup and runtime failure restore safely

r[application_runtime.lifecycle_guard.scenario]
- GIVEN setup partially succeeds or drawing, polling, reading, effect delivery, or application update returns an error
- WHEN control leaves the runtime
- THEN the guard MUST unwind acquired capabilities in a safe order, preserve the primary error, report restoration failures, and avoid claiming cleanup for capabilities that were never acquired.

### Requirement: Cross-renderer runtime boundary

r[application_runtime.renderer_boundary] Ratcore MUST NOT depend on the Subwayrat or Meteorite executor, and cross-renderer parity MUST compare typed intents/messages, accepted models, declarative effects, projections, and diagnostics rather than requiring identical event-loop implementations.

#### Scenario: Renderers share semantics, not executors

r[application_runtime.renderer_boundary.scenario]
- GIVEN Subwayrat and Meteorite adapt an equivalent user intent to shared update logic
- WHEN each renderer processes the resulting transition
- THEN equivalent semantic state, effects, and diagnostics MUST be observable while terminal handles, Dioxus signals, renderer caches, and scheduling remain renderer-owned.

### Requirement: External architecture source adoption record

r[application_runtime.source_adoption] The system MUST record the reviewed Iced and `ratatui-elm` source revisions, adopted and adapted concepts, rejected direct dependencies, compatibility constraints, and attribution obligations before implementation is represented as source adoption.

#### Scenario: Adoption does not hide incompatible coupling

r[application_runtime.source_adoption.scenario]
- GIVEN an external architecture or runtime is used as a reference
- WHEN Rats documents or implements the adaptation
- THEN the evidence MUST identify whether ideas or code were used, preserve required notices for copied code, and MUST NOT imply compatibility with Iced widgets or Ratatui 0.29 types.

### Requirement: Application runtime verification

r[application_runtime.verification] The runtime pilot MUST have paired pure transition, lifecycle failure, effect ownership, invalidation, renderer-boundary, focused package, dependency-direction, and lint evidence before the application-runtime contract is accepted.

#### Scenario: Runtime evidence is bounded and fail-closed

r[application_runtime.verification.scenario]
- GIVEN the Subwayrat pilot and cross-renderer semantic checks are implemented
- WHEN closeout validation runs
- THEN evidence MUST name the tested package slices, lifecycle limitations, task cancellation policy, redraw behavior, and remaining blockers and MUST NOT weaken lint failures or claim one shared executor for both renderers.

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
