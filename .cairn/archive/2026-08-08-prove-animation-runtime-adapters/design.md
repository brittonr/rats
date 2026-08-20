## Context

The current shared module names Subwayrat and Meteorite adapters and returns renderer implementation strings. The showcase calls the sampler with a fixed midpoint. This structure proves vocabulary parity, but it does not prove runtime scheduling or mounted cleanup.

Mounted tabs already have shared selection semantics and renderer adapters in `rat-widgets` and `met-widgets`. A committed tab selection provides a bounded trigger for one presentation-only animation.

## Decisions

### 1. Keep the shared player free of renderer knowledge

Ratcore returns typed semantic samples, lifecycle events, diagnostics, and scheduling intents. It does not return TachyonFX function names, CSS property names, or a closed renderer enum.

The current projection API remains as a compatibility surface during migration. New runtime code uses renderer-owned capability mapping.

### 2. Use accepted selection commit as the trigger

A mounted-tabs adapter starts the selection animation only after the caller accepts a `SelectionCommitted` transition. Focus proposals, rejected inputs, and stale selection requests do not start animation.

The animation does not write selected tab state. It projects the current accepted tab identity and generation into presentation state.

### 3. Keep time and scheduling in each shell

The terminal shell obtains time from its event loop and converts it to `AnimationTime`. It translates scheduling intent into poll timeout and redraw behavior.

The Meteorite shell obtains browser or framework time and converts it at its adapter boundary. It translates scheduling intent into Dioxus or browser frame work.

Neither adapter passes clock handles, tasks, subscriptions, DOM nodes, or terminal handles into Ratcore.

### 4. Replace presentation players on rapid commits

Each tabs surface owns one selection-animation slot. A new accepted selection commit cancels the current player and starts a new player for the new selected target.

Replacement never rewrites tab history or selection authority. Stale generations fail before presentation replacement.

### 5. Use renderer-native visual mechanisms

The Subwayrat adapter maps supported semantic samples to TachyonFX effects after widget rendering. It applies effects only to the supplied tab region.

The Meteorite adapter maps the same semantic samples to CSS classes or variables. The DOM and CSS remain renderer-owned.

If a renderer lacks the requested capability, the adapter applies a documented snap or no-op fallback and returns a stable diagnostic.

### 6. Make cleanup explicit

Unmount, terminal teardown, target removal, and surface replacement cancel adapter-owned players and pending frame work. Late ticks cannot mutate removed targets.

Cleanup evidence records aggregate lifecycle classes. It does not expose host handles or environment data.

### 7. Hash shared state before renderer projection

The shared-state hash uses the shared animation ID, target ID, phase, logical time checkpoint, iteration, direction, progress, completion, events, and diagnostics. It excludes renderer labels, implementation hints, artifact paths, CSS, terminal cells, and divergence text.

Renderer snapshot and artifact hashes include renderer-owned projection material. The same shared checkpoint must produce the same shared-state hash in both adapters.

### 8. Preserve accessibility and authority boundaries

The shell supplies motion preference as a fact. Ratcore evaluates the clip policy. The renderer applies only the returned presentation result.

Tabs state remains canonical in the existing shared tabs reducer and caller commit path. Animation cannot delay, reject, repair, or authorize a selection commit.

## Validation Strategy

- Drive accepted and rejected tab selection inputs through both mounted adapters.
- Drive explicit time checkpoints through start, midpoint, completion, and replacement.
- Test reduced-motion snap and no-op results.
- Test unmount, target removal, stale time, stale generation, and missing capability.
- Compare shared-state hashes and keep renderer artifact hashes distinct.

## Risks

- Framework callbacks can introduce nondeterministic evidence. Fixtures record normalized logical checkpoints instead of wall-clock timestamps.
- TachyonFX can mutate cells outside the intended target. The adapter uses the supplied tab region and tests adjacent cells.
- CSS transition events can arrive late. Shared completion comes from the player, not a DOM event.
