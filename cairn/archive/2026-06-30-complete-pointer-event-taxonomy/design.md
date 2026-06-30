## Context

Evidence from the current workspace shows partial support:

- `ratcore/src/pointer/routing.rs` has immutable hit maps and routes normalized events with primary/secondary/middle/none buttons and down/move/up/cancel phases.
- `subwayrat/crates/rat-showcase/src/main.rs` enables mouse capture but handles only left-button down plus scroll up/down in the showcase shell.
- `subwayrat/crates/rat-ratzilla/src/main.rs` maps Ratzilla moved/entered/exited/unidentified events to an unknown-button diagnostic.
- Meteorite components use DOM handlers directly for click, hover, context menu, and selection behavior.

## Decisions

### 1. Model complete events before renderer wiring

**Choice:** Extend the shared event model before adding more adapter behavior.

**Rationale:** Renderer adapters should normalize into one stable contract. Adding shell-specific support first would preserve the current fragmentation and make parity evidence harder to validate.

### 2. Keep normalized events deterministic and handle-free

**Choice:** Store semantic fields only: coordinates, coordinate space, phase, button, button set, wheel delta, click count, source, modifiers, and optional capture target.

**Rationale:** The pure core must be testable without a browser, terminal, timer, process, or event-loop object. Renderer-specific lifetimes stay in the imperative shell.

### 3. Separate routing from mutation

**Choice:** Route events into typed pointer outcomes and diagnostics. Application state changes remain caller-owned.

**Rationale:** Full mouse support spans activation, selection, dragging, scroll, and context menus. Shared routing can identify the target and intended class, but widget/domain reducers own mutation policy.

### 4. Treat unsupported backend details as first-class diagnostics

**Choice:** If a backend reports an event or source the shared model cannot represent, normalization returns a deterministic unsupported-kind diagnostic.

**Rationale:** Terminal mouse support varies, and browser/Ratzilla APIs do not expose identical details. Failing closed is safer than pretending partial behavior is complete.

## Risks / Trade-offs

- Public enum expansion can touch multiple crates. Use compatibility constructors and named constants to reduce churn.
- Wheel and drag semantics differ across terminals and browsers. Store normalized logical deltas and phases rather than backend-native units.
- Double-click and context-menu behavior may be renderer-synthesized. The core should accept normalized click counts/context intents without owning timing thresholds.
- Full support can only be claimed after renderer adapters and replay/parity evidence land; this change is the shared foundation.
