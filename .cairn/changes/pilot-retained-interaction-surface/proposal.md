## Why

The Subwayrat showcase stores renderer-owned widget areas and hit-map data across draw and input operations. The ownership and replacement rules are not one explicit contract.

An event can arrive after application state changes but before the next successful draw. Failed or partial draws also need a deterministic routing policy.

A bounded retained interaction surface can hold the geometry and identities from the last successful draw. Current application state must still perform final validation before any command or effect.

## What Changes

- Inventory showcase geometry, focus, hit maps, modal facts, pointer capture, draw failure, and input-routing state.
- Define a renderer-owned interaction surface with a generation, viewport facts, immutable hit map, focus projection, modal projection, and bounded diagnostics.
- Build a candidate during one draw and commit it only after the draw succeeds.
- Route input through the last committed surface until a later successful draw replaces it.
- Attach the observed surface generation and typed target identity to every routed intent.
- Revalidate current action, context, target, capability, revision, and authorization before an application message or effect.
- Add stale, missing, failed-draw, resize, modal, capture, and duplicate-target tests.
- Keep the pilot local to `rat-showcase` until measurements justify reusable extraction.
- Record the pinned `ratcn` retained-surface reference and rejected runtime coupling.

## Out of Scope

- The `ratcn` dependency, a universal component trait, two-pass declarations, retained callbacks, or a shared Subwayrat and Meteorite executor.
- Ratcore ownership of Ratatui geometry, component instances, physical events, clocks, terminal handles, or downstream state.
- A claim that old visible state authorizes a current action or effect.
- Promotion to `rat-starter` or other applications without a separate adoption decision.

## Impact

- **Files**: `rat-showcase` draw and input shell, renderer-owned surface types, focused tests, and application-runtime evidence.
- **Dependencies**: no new runtime, async, renderer, callback, or event-loop dependency.
- **Compatibility**: visible routing follows the last successful frame. Current authority still decides whether the routed proposal is valid.
- **Testing**: events before first draw, successful replacement, failed draw, stale generation, resize, hidden and disabled targets, modal capture, and pointer capture cleanup.
