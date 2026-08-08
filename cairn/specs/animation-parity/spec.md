# Animation Parity Specification

## Purpose

Defines renderer-neutral animation semantics so Subwayrat can use terminal-cell effects and Meteorite can use web-native animation while preserving shared logical behavior and parity evidence.

## Requirements

### Requirement: Shared animation timeline
r[animation_parity.shared_timeline] The system MUST define animation state as renderer-neutral data with stable animation ID, semantic effect family, target scope, duration, delay, easing, playback policy, reduced-motion strategy, progress state, and deterministic diagnostics.

#### Scenario: Timeline advances deterministically
r[animation_parity.shared_timeline.scenario]
- GIVEN an animation state and explicit elapsed-time input
- WHEN the shared reducer advances the timeline
- THEN it returns the next progress state, completion state, emitted effect requests, and diagnostics without reading clocks, renderer state, terminal handles, browser APIs, filesystem data, process state, or environment variables.

### Requirement: Renderer animation adapters
r[animation_parity.renderer_adapters] The system MUST keep renderer-specific animation engines behind adapters that project shared animation intent into Subwayrat/TachyonFX terminal effects or Meteorite/Dioxus/CSS transitions without adding renderer dependencies to `ratcore`.

#### Scenario: Shared animation projects to both renderers
r[animation_parity.renderer_adapters.scenario]
- GIVEN a supported shared animation ID, effect family, target scope, timing policy, and reduced-motion setting
- WHEN Subwayrat and Meteorite render the animation through their adapters
- THEN each adapter preserves the same logical animation ID, progress checkpoints, completion semantics, and diagnostics while using renderer-native visual implementation details.

### Requirement: Animation parity evidence
r[animation_parity.parity_evidence] The system SHOULD publish deterministic replay or snapshot evidence for shared animation scenarios, including fixture ID, renderer labels, shared state hash, logical snapshot hash, artifact paths, BLAKE3 artifact hashes, diagnostics, and documented divergence reasons.

#### Scenario: Parity evidence compares logical behavior
r[animation_parity.parity_evidence.scenario]
- GIVEN Subwayrat and Meteorite render the same shared animation fixture
- WHEN parity evidence is generated
- THEN it records stable logical state and artifact hashes for both renderers, and it treats pixel or CSS implementation differences as acceptable only when the shared logical contract and documented divergence reason are present.

### Requirement: Reduced-motion parity
r[animation_parity.reduced_motion] The system MUST support a deterministic reduced-motion strategy that can snap, shorten, simplify, or no-op animations consistently across Subwayrat and Meteorite projections.

#### Scenario: Reduced motion preserves logical completion
r[animation_parity.reduced_motion.scenario]
- GIVEN a shared animation fixture runs with reduced-motion enabled
- WHEN Subwayrat and Meteorite project the fixture
- THEN both renderers produce deterministic completion or fallback semantics, record the reduced-motion decision in evidence, and avoid requiring terminal-cell or browser-only behavior in shared core.

### Requirement: Animation failure boundary
r[animation_parity.failure_boundary] The system MUST reject or safely degrade invalid timing, duplicate animation IDs, missing targets, unknown easing, unsupported effect families, unsupported playback policies, zero-sized terminal regions, empty DOM scopes, and unavailable renderer adapters with deterministic diagnostics.

#### Scenario: Invalid animation fails closed
r[animation_parity.failure_boundary.scenario]
- GIVEN malformed animation input or a renderer cannot support the requested visual effect
- WHEN the shared reducer or renderer adapter evaluates the animation
- THEN it returns a deterministic diagnostic, preserves the previous accepted shared state where appropriate, emits no unsafe renderer effect, and renders a safe fallback or no-op.

### Requirement: Runtime adapter boundary

r[animation_parity.runtime_adapter_boundary] The system MUST keep renderer capability mapping, time acquisition, frame scheduling, visual effects, target lookup, and cleanup in renderer-owned adapters.

#### Scenario: Adapter drives a shared player

r[animation_parity.runtime_adapter_boundary.scenario]
- GIVEN a valid shared player and a mounted renderer target
- WHEN a renderer adapter supplies logical time and applies the returned transition
- THEN Ratcore evaluates shared state while the adapter owns scheduling, target lookup, and visual execution.

### Requirement: Mounted-tabs animation runtime

r[animation_parity.mounted_tabs_runtime] The system MUST start mounted-tabs presentation animation only after an accepted caller-owned selection commit.

#### Scenario: Accepted selection starts presentation

r[animation_parity.mounted_tabs_runtime.scenario]
- GIVEN a mounted tabs surface and an accepted new selection
- WHEN the caller commits the shared selection transition
- THEN each renderer starts the same semantic animation target without changing selection authority or delaying the commit.

### Requirement: Subwayrat animation runtime

r[animation_parity.subwayrat_runtime] The Subwayrat adapter MUST map shared samples and scheduling intents to terminal lifecycle operations and supported TachyonFX effects.

#### Scenario: Terminal adapter applies bounded effect

r[animation_parity.subwayrat_runtime.scenario]
- GIVEN a supported mounted-tabs sample and supplied tab region
- WHEN the terminal adapter renders a frame
- THEN it applies the effect only to that region and preserves adjacent rendered cells and shared player state.

### Requirement: Meteorite animation runtime

r[animation_parity.meteorite_runtime] The Meteorite adapter MUST map shared samples and scheduling intents to browser lifecycle operations and renderer-owned CSS state.

#### Scenario: Browser adapter applies shared checkpoint

r[animation_parity.meteorite_runtime.scenario]
- GIVEN a supported mounted-tabs sample and mounted DOM target
- WHEN the Meteorite adapter renders the checkpoint
- THEN it applies CSS classes or variables for the shared sample without making DOM events authoritative for player completion.

### Requirement: Runtime motion parity

r[animation_parity.runtime_motion] The runtime adapters MUST preserve shared full-motion, snap, shorten, simplify, and no-op decisions.

#### Scenario: Reduced motion settles consistently

r[animation_parity.runtime_motion.scenario]
- GIVEN equal shared players and reduced-motion input
- WHEN both runtime adapters evaluate and render the transition
- THEN they preserve equal shared completion semantics and apply only renderer-owned fallback visuals.

### Requirement: Runtime cleanup

r[animation_parity.runtime_cleanup] Each adapter MUST cancel presentation players and pending frame work when its target or shell lifecycle ends.

#### Scenario: Late tick after cleanup is safe

r[animation_parity.runtime_cleanup.scenario]
- GIVEN an adapter cancels a player during unmount, target removal, replacement, or terminal teardown
- WHEN a late tick arrives
- THEN the adapter emits no target mutation and returns a stable stale or inactive result.

### Requirement: Renderer-neutral shared hash

r[animation_parity.shared_hash] Shared animation evidence MUST hash pre-projection player state and MUST exclude renderer implementation material.

#### Scenario: Equal checkpoint has equal shared hash

r[animation_parity.shared_hash.scenario]
- GIVEN Subwayrat and Meteorite consume the same accepted player checkpoint
- WHEN each adapter generates evidence
- THEN both rows have the same shared-state hash and can have different snapshot and artifact hashes.

### Requirement: Runtime adapter failure boundary

r[animation_parity.runtime_failure] Runtime adapters MUST fail closed for stale time, stale generation, removed targets, missing capability, unsupported samples, and late lifecycle work.

#### Scenario: Invalid runtime input cannot change authority

r[animation_parity.runtime_failure.scenario]
- GIVEN invalid adapter input or unavailable visual capability
- WHEN the adapter evaluates it
- THEN it returns a deterministic diagnostic or documented fallback and does not change shared tabs state or another target.

### Requirement: Projection compatibility migration

r[animation_parity.compatibility_migration] The system MUST document and test migration from Ratcore renderer implementation hints to renderer-owned capability mapping.

#### Scenario: Existing parity consumers remain classified

r[animation_parity.compatibility_migration.scenario]
- GIVEN an existing showcase consumer uses the old projection API
- WHEN runtime adapters become the preferred path
- THEN the consumer either uses a documented compatibility API or migrates with equivalent shared sample and diagnostic behavior.

### Requirement: Runtime parity evidence

r[animation_parity.runtime_evidence] The system SHOULD publish normalized mounted lifecycle evidence for both runtime adapters.

#### Scenario: Mounted evidence proves logical parity

r[animation_parity.runtime_evidence.scenario]
- GIVEN both adapters run the same mounted-tabs animation fixture
- WHEN evidence captures start, midpoint, replacement or cancellation, completion, reduced motion, and cleanup
- THEN it records equal shared checkpoints, renderer artifacts, diagnostics, and documented visual divergence.

### Requirement: Runtime adapter verification

r[animation_parity.runtime_verification] The system SHALL run focused shared-core, renderer, mounted terminal, browser, matrix, and Cairn checks for the runtime slice.

#### Scenario: Verification keeps authority boundaries visible

r[animation_parity.runtime_verification.scenario]
- GIVEN the runtime adapter change is ready for acceptance
- WHEN its focused checks run
- THEN the evidence identifies Ratcore as player owner, each shell as scheduler and effect owner, and the tabs caller as selection writer.
