## Why

A single animation player can drive one semantic transition. UI motion also needs ordered and concurrent transitions, such as fade-then-reveal, parallel panel changes, and staggered list entry.

Composition must not make renderer shells own hidden child timelines. Ratcore needs a bounded composition model that preserves deterministic samples, events, cancellation, and completion.

## What Changes

- Add stable clip and node identities for animation plans.
- Add sequence, parallel, and stagger composition nodes.
- Evaluate a composition plan from one caller-supplied logical timeline.
- Return child samples and lifecycle events in stable order.
- Define group pause, resume, cancel, and reduced-motion behavior.
- Add explicit limits for node count, depth, samples, and emitted events.

## Out of Scope

- Weighted blending, skeletal animation, and animation state machines.
- Spring physics, velocity transfer, and numerical integration.
- Generic property interpolation and renderer-specific keyframes.
- Runtime mutation of an accepted composition plan.
- Infinite repetition or unbounded event output.

## Impact

- **Files**: Ratcore animation composition modules, tests, examples, and animation runtime documentation.
- **API**: new plan and node contracts build on the clockless player types.
- **Testing**: deterministic ordering, nested timing, group lifecycle, reduced-motion, capacity, and malformed-graph tests.
- **Dependencies**: this change depends on `build-clockless-animation-player-core` and adds no renderer dependency.
