## Context

The current animation module combines intent validation, progress sampling, reduced-motion policy, renderer labels, implementation hints, and evidence generation. The module proves a parity slice, but it does not provide a reusable player lifecycle.

Web Animations separates a timeline, a player, and an effect. Flutter separates controller progress, easing curves, and value tweens. Rats uses the same boundaries, but the host supplies all timeline values.

## Decisions

### 1. Use caller-supplied logical time

Ratcore defines `AnimationTime` and `AnimationDuration` role types. The player reducer accepts explicit time in each time-sensitive input.

The reducer never reads `Instant`, a browser timeline, a terminal event loop, or an asynchronous runtime. Each shell converts its clock into the documented logical time scale.

### 2. Separate immutable clips from mutable player state

`AnimationClip` contains duration, delay, easing, playback, direction, and reduced-motion policy. `AnimationPlayer` contains identity, target identity, phase, accepted time, pause accounting, iteration, and completion state.

The public model uses `AnimationId` and `AnimationTargetId`. Equal backing text does not make these identity domains interchangeable.

### 3. Use a pure lifecycle reducer

The reducer accepts inputs equivalent to `Start`, `Tick`, `Pause`, `Resume`, `Cancel`, and `MotionPreferenceChanged`. It returns the next player, optional samples, lifecycle events, diagnostics, and an `AnimationScheduleIntent`.

The schedule intent can request no work, a redraw, continued timeline service, or a wake at a logical time. The caller remains the scheduler and final validator.

### 4. Compute timeline phase before easing

The reducer first computes delay, active duration, iteration, direction, and completion. It then applies easing to the iteration progress.

Completion never depends on the eased value. An easing curve can transform a sample, but it cannot extend or complete the timeline.

### 5. Keep playback finite in the first player

The first player supports once, a finite repeat count, forward, reverse, and ping-pong direction. It rejects zero iteration counts and arithmetic overflow.

A large tick can cross more than one iteration. The reducer emits crossed lifecycle events once and in deterministic order.

### 6. Apply reduced motion through explicit policy

The caller supplies the current motion preference. Each clip defines a policy such as snap, shorten, simplify, or no-op.

If the preference changes during playback, one explicit reducer input applies the policy. Snap and no-op settle the player deterministically without renderer-specific behavior.

### 7. Preserve the current sampling API during migration

The current `AnimationIntent` and `advance_animation` entry points remain as compatibility wrappers where possible. The wrappers create a one-shot clip and sample it from explicit elapsed time.

The migration documents behavior changes. These changes include typed vocabulary, timeline-based completion, and stable diagnostic classes.

### 8. Keep renderer mapping outside this change

This change does not move or extend TachyonFX and CSS mappings. A dependent Cairn moves those mappings behind renderer-owned runtime adapters.

## Invariants

- Accepted logical time never regresses.
- Pause time does not advance active progress.
- Cancelled and completed players do not restart from a tick.
- Progress stays in `0..=10_000`.
- Each accepted input returns deterministic state, events, samples, and diagnostics.
- Invalid input leaves the previous accepted player unchanged.

## Validation Strategy

- Add table tests for every phase and accepted input.
- Add boundary tests at delay start, iteration edges, and final completion.
- Add large-tick tests that cross multiple iterations.
- Add negative tests for time regression, invalid transitions, zero durations, zero repeats, overflow, and unknown references.
- Run focused Ratcore formatting, tests, Clippy policy checks, and Cairn validation.

## Risks

- Compatibility wrappers can hide different lifecycle semantics. The wrappers remain one-shot and receive explicit migration notes.
- Absolute logical time can use a different scale in each host. The type documentation must define one scale at each adapter boundary.
- Large ticks can create many events. The player must use an explicit event bound or a summarized crossing event.
