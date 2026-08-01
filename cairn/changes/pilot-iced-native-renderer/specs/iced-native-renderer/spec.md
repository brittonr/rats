# Iced Native Renderer Specification Delta

## Purpose

Defines a bounded experimental Iced native renderer pilot that consumes Ratcore semantics through thin adapters and must earn promotion through truthful native evidence.

## ADDED Requirements

### Requirement: Iced dependency audit

r[iced_native_renderer.dependency_audit] The pilot MUST record the selected Iced release/revision, license, Rust/MSRV compatibility, native backend and features, default-feature decision, resolved dependency impact, supported first platform, runtime assumptions, and update owner before Iced is added to the workspace.

#### Scenario: Dependency scope is explicit

r[iced_native_renderer.dependency_audit.scenario]
- GIVEN an Iced version and backend are proposed
- WHEN dependency evidence is reviewed
- THEN every enabled feature and native system assumption MUST have a pilot need, incompatible or duplicate dependencies MUST be visible, and Iced MUST remain absent from Ratcore and existing renderer default dependencies.

### Requirement: Experimental Iced showcase shell

r[iced_native_renderer.pilot_shell] The system SHALL provide an opt-in `iced-showcase` library and native binary registered as experimental renderer family `iced` and target `iced-native`, with framework and backend ownership confined to that package.

#### Scenario: Pilot does not alter maintained shells

r[iced_native_renderer.pilot_shell.scenario]
- GIVEN the Iced package is included in the unified workspace
- WHEN existing and Iced-focused validation profiles run
- THEN the Iced target MUST build through its explicit profile while Subwayrat terminal/Ratzilla and Meteorite launch and dependency behavior remain unchanged.

### Requirement: Iced runtime boundary

r[iced_native_renderer.runtime_boundary] Iced messages MAY normalize into Ratcore commands and events and MAY execute returned declarative effects after pure transitions complete, but Iced elements, tasks, subscriptions, events, windows, themes, renderer state, graphics resources, and executors MUST remain renderer-owned.

#### Scenario: Shared semantics do not require a shared executor

r[iced_native_renderer.runtime_boundary.scenario]
- GIVEN an Iced message represents an intent handled by a Ratcore reducer
- WHEN the Iced update path processes it
- THEN accepted or preserved state, effects, diagnostics, and invalidation intent MUST come from the shared transition while task execution and view construction remain in the Iced shell.

### Requirement: Iced theme projection

r[iced_native_renderer.theme_projection] The Iced package MUST map shared semantic theme roles and component states into Iced-owned style values through checked conversion without adding Iced types to Ratcore.

#### Scenario: Invalid theme input fails before style construction

r[iced_native_renderer.theme_projection.scenario]
- GIVEN a shared theme has malformed colors, missing required roles, unsupported values, or stale source metadata
- WHEN the Iced projection is built
- THEN it MUST return deterministic diagnostics and MUST NOT silently substitute unrelated defaults or partially construct an accepted style set.

### Requirement: Bounded Iced fixture slice

r[iced_native_renderer.fixture_slice] The pilot MUST project `theme.tokens`, `chrome.shell`, and the workspace-shell positive and negative replay states from shared data, preserving stable identities, state labels, action enablement, focus, task status, effects, and diagnostics while keeping widget markup and layout Iced-owned.

#### Scenario: Unsupported fixtures remain visible

r[iced_native_renderer.fixture_slice.scenario]
- GIVEN the shared catalog contains fixtures outside the pilot slice
- WHEN Iced fixture coverage is summarized
- THEN only evidenced pilot fixtures MAY be marked supported and every selected missing or unsupported fixture MUST remain visible with a reason and next action.

### Requirement: Iced input adapters

r[iced_native_renderer.input_adapters] The Iced package MUST normalize the keyboard, text, pointer, wheel, drag/capture, modifier, resize, focus, and close event classes required by the pilot into renderer-neutral inputs with checked coordinate and scale conversion and deterministic unsupported diagnostics.

#### Scenario: Invalid native geometry preserves state

r[iced_native_renderer.input_adapters.scenario]
- GIVEN an Iced event contains NaN, infinite, negative, overflowing, invalid-scale, stale-target, disabled-target, unsupported-button, unsupported-phase, or impossible geometry data
- WHEN the adapter and shared router evaluate it
- THEN they MUST return a stable diagnostic, MUST NOT store the native event in Ratcore, and MUST preserve the last accepted domain state.

### Requirement: Iced replay evidence

r[iced_native_renderer.replay_evidence] The Iced workspace-shell adapter MUST execute existing renderer-neutral positive and negative replay scripts through the authoritative Ratcore model and reducer and MUST bind accepted state, effects, diagnostics, and semantic projection content to deterministic BLAKE3 evidence.

#### Scenario: Replay does not duplicate behavior

r[iced_native_renderer.replay_evidence.scenario]
- GIVEN equivalent workspace-shell scripts run through existing replay and Iced adapters
- WHEN each sequence completes
- THEN authoritative state, focus, task rollups, effects, and diagnostics MUST agree, while Iced layout and semantic artifact formatting remain adapter-owned.

### Requirement: Native Iced render smoke

r[iced_native_renderer.native_smoke] The pilot MUST provide bounded native evidence that initializes the selected Iced window/backend, reaches an initial render for fixed fixture IDs, processes at least one application interaction, emits a validated target/version/backend/result receipt, and exits deterministically.

#### Scenario: Build success is not render success

r[iced_native_renderer.native_smoke.scenario]
- GIVEN the binary compiles but native initialization, display connection, graphics adapter, font loading, first render, interaction, or bounded exit fails
- WHEN smoke validation runs
- THEN native-render status MUST remain incomplete with a diagnostic naming the failed stage and compile evidence MUST NOT satisfy the render requirement.

### Requirement: Iced promotion gate

r[iced_native_renderer.promotion_gate] The pilot MUST end with a documented promote, defer, or remove decision based on semantic reuse, adapter duplication, dependency and compile cost, native evidence reliability, platform and accessibility scope, maintenance ownership, and remaining parity gaps.

#### Scenario: Pilot does not self-promote

r[iced_native_renderer.promotion_gate.scenario]
- GIVEN the bounded pilot has completed its evidence collection
- WHEN the decision is recorded
- THEN promotion MUST open a separate Cairn for maintained scopes and public commitments, defer MUST name blockers and revisit triggers, or removal MUST remove implementation dependencies while preserving findings.

### Requirement: Iced dependency boundary

r[iced_native_renderer.boundary] Iced, native windowing, graphics backend, and Iced executor dependencies MUST terminate in the experimental Iced package and MUST NOT enter Ratcore, Subwayrat, Meteorite, or reusable default feature sets.

#### Scenario: Dependency direction remains renderer-owned

r[iced_native_renderer.boundary.scenario]
- GIVEN workspace metadata and source imports are inspected after the pilot is added
- WHEN dependency-boundary validation runs
- THEN Ratcore and existing renderer libraries MUST remain free of Iced/framework-native types and only the Iced shell MAY own native runtime and graphics resources.

### Requirement: Iced pilot verification

r[iced_native_renderer.verification] The pilot MUST publish dependency, theme, fixture, input, replay, native-smoke, parity, unsupported-platform, boundary, focused package, lint, and Cairn evidence before closeout or promotion consideration.

#### Scenario: Verification remains bounded and truthful

r[iced_native_renderer.verification.scenario]
- GIVEN the experimental target is implemented
- WHEN closeout validation runs
- THEN evidence MUST distinguish compile, replay, semantic projection, visual snapshot, and native-render roles, name unsupported capabilities and blockers, preserve existing maintained renderer checks, and MUST NOT claim full Iced parity or a stable public component stack.