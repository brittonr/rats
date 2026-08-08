## Phase 1: Typed model

- [x] [serial] r[animation_runtime.typed_contract] Define semantic animation and target IDs, logical time and duration roles, typed vocabularies, immutable clips, player phases, inputs, outputs, diagnostics, and scheduling intents.
- [x] [parallel] r[animation_runtime.typed_contract.scenario] Add type-separation and construction tests for IDs, time values, clips, and player state.
- [x] [parallel] r[animation_runtime.failure_boundary] Define capacity, overflow, malformed-input, and invalid-transition diagnostics before reducer implementation.

## Phase 2: Player reducer

- [x] [serial] r[animation_runtime.player_reducer] Implement pure start, tick, pause, resume, cancel, and motion-preference transitions with caller-supplied logical time.
- [x] [parallel] r[animation_runtime.player_reducer.scenario] Add deterministic phase, pause-accounting, cancellation, completion, and scheduling-intent tests.
- [x] [parallel] r[animation_runtime.failure_boundary.scenario] Prove that regressing time and invalid phase transitions preserve the previous accepted player.

## Phase 3: Sampling and playback

- [x] [serial] r[animation_runtime.sampling] Separate linear timeline progress, easing, completion, and renderer-neutral samples.
- [x] [parallel] r[animation_runtime.sampling.scenario] Add exact checkpoint tests for delay boundaries, easing, completion, and progress bounds.
- [x] [serial] r[animation_runtime.playback] Implement once, finite repeat, forward, reverse, and ping-pong playback with deterministic iteration events.
- [x] [parallel] r[animation_runtime.playback.scenario] Add exact-boundary and large-tick tests for iteration direction, skipped intervals, final samples, and event order.
- [x] [parallel] r[animation_runtime.motion_preference] Implement full-motion, snap, shorten, simplify, and no-op policy evaluation for start-time and runtime preference changes.

## Phase 4: Compatibility and validation

- [x] [serial] r[animation_runtime.compatibility] Adapt the existing elapsed-time API to the player model or document each retained compatibility behavior.
- [x] [parallel] r[animation_runtime.compatibility.scenario] Compare existing fade, highlight, slide, delay, easing, and reduced-motion fixtures before and after migration.
- [x] [serial] r[animation_runtime.verification] Update animation and invariant documentation, then run focused formatting, Ratcore tests, workspace checks, and Cairn gates.
