# Animation Parity Specification Delta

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
