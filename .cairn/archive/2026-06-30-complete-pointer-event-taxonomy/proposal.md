## Why

We have a shared pointer router, but it is not yet sufficient to claim full mouse support. The current model routes normalized primary-click-style events through hit maps, while renderer shells still treat wheel, hover, drag/update/release, double-click, context/right-click, button-state, capture, and some terminal/browser variants as local behavior or unsupported diagnostics.

A complete mouse-support effort needs the shared event vocabulary first so Subwayrat, Ratzilla, and Meteorite adapters can target the same deterministic core instead of growing divergent ad hoc mappings.

## What Changes

- Extend `ratcore::pointer_input_routing` with a complete renderer-neutral mouse/pointer event taxonomy: coordinate space, phase, buttons, button-state, wheel delta, click count, source, modifiers, and unsupported-kind diagnostics.
- Add explicit pointer-capture lifecycle semantics for drag/update/release/cancel paths, including stale-target and disabled-target diagnostics.
- Classify routed pointer outcomes by interaction intent so adapters can distinguish activation, context menu, wheel/scroll, hover, drag start/update/commit/cancel, and no-op diagnostics.
- Preserve the functional-core boundary: the shared core consumes immutable normalized events and hit maps; DOM, Ratzilla, and crossterm event objects remain renderer-owned.

## Impact

- **Files**: `ratcore/src/pointer/*`, related public re-exports, pointer-routing docs, accepted `cairn/specs/pointer-input-routing/spec.md` when synced.
- **Testing**: positive and negative ratcore tests for all event kinds, button/phase normalization, capture lifecycle, wheel deltas, double-click/context classifications, unsupported input, stale captures, disabled/hidden targets, and no-target routes.
