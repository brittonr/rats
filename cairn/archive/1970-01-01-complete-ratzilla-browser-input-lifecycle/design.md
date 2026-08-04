## Context

`rat-ratzilla/src/main.rs` passes constant grid bounds to the shared mouse adapter. Ratzilla events expose button/click/move/enter/exit and Control/Alt/Shift, but current evidence records missing wheel/drag synthesis and mouse Meta. The pure pointer taxonomy already represents these capabilities, so the missing work belongs at the browser shell edge.

## Decisions

### 1. Measurements are explicit, generation-bound facts

The shell records current host pixel size, measured cell/grid size, device scale where relevant, and a monotonically increasing measurement generation. Pointer normalization uses the same accepted generation that produced the visible frame/hit map. Zero, non-finite, overflowing, stale, detached, or impossible measurements yield diagnostics and no route.

A `ResizeObserver` or stable backend resize callback is owned by the WASM shell. Resize requests enter typed shell messages, rebuild terminal geometry under finite bounds, and redraw. Constants may remain test fixtures but cannot authorize runtime bounds.

### 2. One physical event has one normalization owner

Use Ratzilla event registration for facts it exposes. A direct DOM listener may fill a documented missing capability such as wheel, pointer capture, Meta, touch, or composition only when the same physical event is not also dispatched through Ratzilla. Listener registration records source/capability ownership and uses event identity/phase rules to prevent duplicate activation.

Direct DOM facts are immediately copied into plain adapter values; raw events and JS closures do not enter Ratcore or retained widget state.

### 3. Capability status is truthful

Each input class is `complete`, `partial`, `unsupported`, or `blocked` for the exact Ratzilla/browser adapter. Complete requires mounted browser evidence. Pure normalization tests and simulated fallback remain useful but cannot promote runtime status. Composition commits text only after the browser reports committed input; repeat, dead keys, unavailable physical location, touch gestures, or pointer capture failures preserve state and report bounded diagnostics.

### 4. Lifecycle owns cleanup exactly once

A shell mount handle owns terminal/backend state, observer registrations, event listeners, animation/redraw registration, active pointer capture, and host association. Unmount detaches listeners/observers, releases capture, stops redraw, clears the shell-owned mount registry, and is idempotent. Detached-host callbacks and post-unmount events cannot mutate state.

## Validation Strategy

- Pure tests for measurement conversion, generation mismatch, grid bounds, wheel units, drag transitions, capture loss, composition/repeat, modifiers, touch source, and unsupported facts.
- Browser scenarios for resize before/after input, wheel, drag/cancel, Meta when exposed, touch where stable, focus transfer, composition commit/rejection, and repeated mount/unmount.
- Event counters proving one physical event produces at most one accepted route.
- Detached host, zero size, stale measurement, stale capture, observer failure, listener registration failure, backend failure, and post-unmount input negatives.
- Existing Enter/Escape/click and full mouse fallback evidence remain passing but do not substitute for new browser scenarios.
