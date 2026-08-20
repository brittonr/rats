# Animation Runtime Specification Delta

## Purpose

Defines a clockless animation player that advances from caller-supplied logical time and returns renderer-neutral state, samples, events, diagnostics, and scheduling intents.

## ADDED Requirements

### Requirement: Typed animation contract

r[animation_runtime.typed_contract] The system MUST define distinct animation IDs, target IDs, logical times, durations, clips, player phases, inputs, samples, events, diagnostics, and scheduling intents.

#### Scenario: Identity and time roles remain distinct

r[animation_runtime.typed_contract.scenario]
- GIVEN an animation clip and player use valid typed identities and time values
- WHEN a caller constructs or samples the player
- THEN the compiler and constructors prevent accidental exchange of animation IDs, target IDs, logical times, durations, and normalized progress.

### Requirement: Pure player reducer

r[animation_runtime.player_reducer] The system MUST reduce start, tick, pause, resume, cancel, and motion-preference inputs without acquiring time or executing host effects.

#### Scenario: Player lifecycle advances deterministically

r[animation_runtime.player_reducer.scenario]
- GIVEN an accepted player and an explicit input with logical time
- WHEN the reducer evaluates the input
- THEN it returns deterministic player state, samples, lifecycle events, diagnostics, and scheduling intent without reading a clock or renderer.

### Requirement: Timeline and sample separation

r[animation_runtime.sampling] The system MUST compute delay, active progress, iteration, direction, and completion before it applies easing to renderer-neutral sample progress.

#### Scenario: Easing does not control completion

r[animation_runtime.sampling.scenario]
- GIVEN a valid clip with a non-linear easing function
- WHEN explicit logical time reaches the clip end
- THEN the player completes from timeline position and returns the final sample independently of the easing implementation.

### Requirement: Finite playback policies

r[animation_runtime.playback] The system MUST support once, finite repeat, forward, reverse, and ping-pong playback with bounded deterministic iteration handling.

#### Scenario: Large tick crosses iterations

r[animation_runtime.playback.scenario]
- GIVEN a running finite player
- WHEN one accepted tick crosses one or more iteration boundaries
- THEN the reducer returns the correct iteration, direction, progress, completion state, and bounded event sequence.

### Requirement: Runtime motion preference

r[animation_runtime.motion_preference] The system MUST apply full-motion, snap, shorten, simplify, or no-op policy from explicit motion-preference input.

#### Scenario: Preference changes during playback

r[animation_runtime.motion_preference.scenario]
- GIVEN a running player and a reduced-motion policy
- WHEN the caller submits a motion-preference change
- THEN the reducer applies the policy deterministically and does not require terminal, browser, CSS, or effect-engine state.

### Requirement: Animation compatibility boundary

r[animation_runtime.compatibility] The system MUST preserve or explicitly document the current one-shot elapsed-time behavior during migration to the player API.

#### Scenario: Existing sampler uses the player model

r[animation_runtime.compatibility.scenario]
- GIVEN a supported current animation intent and explicit elapsed time
- WHEN the compatibility sampler evaluates it
- THEN it returns the documented progress, effect request, completion, and reduced-motion result through the new timeline semantics.

### Requirement: Animation runtime failure boundary

r[animation_runtime.failure_boundary] The system MUST reject regressing time, invalid phase transitions, zero duration, zero iteration count, overflow, and malformed required values with stable diagnostics.

#### Scenario: Invalid input preserves accepted state

r[animation_runtime.failure_boundary.scenario]
- GIVEN an accepted player and invalid input
- WHEN the reducer evaluates the input
- THEN it returns a deterministic diagnostic, emits no unsafe sample or event, and preserves the previous accepted player.

### Requirement: Animation runtime verification

r[animation_runtime.verification] The system SHALL maintain deterministic positive, negative, boundary, compatibility, and renderer-independence evidence for the animation player.

#### Scenario: Core verification requires no host runtime

r[animation_runtime.verification.scenario]
- GIVEN the animation runtime test suite
- WHEN the focused Ratcore checks run
- THEN the tests require no terminal, browser, clock, filesystem, process, network, environment, or asynchronous runtime access.
