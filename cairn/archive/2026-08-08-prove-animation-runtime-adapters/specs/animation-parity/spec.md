# Animation Parity Specification Delta

## Purpose

Extends animation parity from fixed progress samples to mounted runtime adapters with caller-owned time, scheduling, visual effects, and cleanup.

## ADDED Requirements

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
