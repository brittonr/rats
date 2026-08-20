## Design

### Shared core

`ratcore` owns animation intent, not renderer effects. The shared model should represent stable animation IDs, semantic effect families, target scopes, duration, delay, easing, playback policy, reduced-motion strategy, and diagnostics as plain data. Reducers advance animation state from explicit elapsed-time inputs and return immutable state plus diagnostics. They do not read clocks, terminals, DOM APIs, CSS state, or process/environment data.

### Renderer adapters

Subwayrat projects shared animation intent to Ratatui buffers. Where TachyonFX is available, the adapter may translate supported effect families into TachyonFX effects. Unsupported families produce deterministic fallbacks or diagnostics.

Meteorite projects the same shared intent to Dioxus state and CSS classes or variables. It should preserve logical state, reduced-motion behavior, and completion semantics even when the visual implementation differs from Terminal effects.

### Parity model

Parity is logical, not pixel-identical. Evidence compares stable animation IDs, normalized progress checkpoints, target scopes, reduced-motion decisions, diagnostics, and renderer artifact hashes. Subwayrat may use terminal-cell fades or sweeps while Meteorite uses CSS transitions, as long as the shared logical contract is satisfied and divergence is documented.

### Functional core and imperative shell

The functional core is the `ratcore` animation reducer and validators. The imperative shells are renderer adapters that own clocks, frame scheduling, buffer mutation, Dioxus effects, CSS injection, and browser or terminal lifecycle integration.

### Failure behavior

Invalid timing, unknown easing, unsupported effect families, missing targets, zero-area terminal regions, empty DOM scopes, and disabled animation preferences must fail closed. The reducer returns deterministic diagnostics and the adapters render a safe fallback or no-op without corrupting accepted application state.
