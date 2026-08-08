## Why

The current `ratcore::animation_parity` module samples one intent from elapsed time. It does not model start, pause, resume, cancel, iteration, direction, or host scheduling intent. Its public contract also uses strings for closed vocabularies.

Rats needs a clockless animation player before renderer adapters can run animations through a complete lifecycle. Ratcore must keep time acquisition, frame scheduling, and visual effects in caller-owned shells.

## What Changes

- Add semantic types for animation, target, and timeline identity.
- Replace closed string vocabularies with typed easing, playback, direction, phase, and reduced-motion values.
- Add a pure player reducer for start, tick, pause, resume, cancel, and motion-preference inputs.
- Separate timeline completion from easing and renderer projection.
- Add finite once, repeat, reverse, and ping-pong playback semantics.
- Return samples, lifecycle events, diagnostics, and scheduling intents without reading a clock.
- Keep compatibility wrappers for the current elapsed-time sampler during migration.

## Out of Scope

- Renderer-specific effects, CSS, Dioxus, Ratatui buffers, and TachyonFX types.
- Property-value interpolation, keyframes, spring physics, and velocity integration.
- Sequence, parallel, stagger, graph, and weighted-blend composition.
- Timer creation, asynchronous tasks, event-loop ownership, and redraw execution.

## Impact

- **Files**: `ratcore/src/animation.rs` or a new `ratcore/src/animation/` module tree, focused tests, invariant documentation, and compatibility documentation.
- **API**: new typed player contracts become the preferred API. Existing parity functions remain available during the migration period.
- **Testing**: deterministic lifecycle, timing, playback, reduced-motion, boundary, malformed-input, and compatibility tests.
- **Dependencies**: no renderer, asynchronous runtime, or clock dependency enters Ratcore.
