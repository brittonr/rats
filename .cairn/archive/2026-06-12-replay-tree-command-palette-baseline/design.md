## Context

Replay is most useful when it covers real widget behavior rather than only validating the generic script format. Tree and command palette interactions are good first adopters because they exercise navigation, selection, text filtering, disabled states, and cancellation without requiring external services.

## Decisions

### 1. Replay pure widget models first

**Choice:** Replay fixtures drive renderer-neutral model adapters before any terminal or browser shell code is involved.

**Rationale:** Pure replay keeps tests fast, deterministic, and independent of input backends. Renderer shells can later reuse the same scripts as integration evidence.

### 2. Use logical events only

**Choice:** Scripts describe logical key, text, focus, command, and assertion events rather than raw terminal or DOM events.

**Rationale:** Logical events can project into both Subwayrat and Meteorite without encoding backend-specific event shapes in shared fixtures.

### 3. Bind accepted outcomes to state snapshots

**Choice:** Each accepted replay fixture records expected state and optional BLAKE3 snapshot hashes for renderer evidence.

**Rationale:** State snapshots catch behavior regressions now; renderer snapshots can be added incrementally without changing the replay script contract.

## Risks / Trade-offs

- Tree and command palette adapters may expose gaps in existing widget models. Mitigation: extract only the deterministic core needed for replay and leave rendering shells thin.
- Renderer-specific keyboard behavior can differ. Mitigation: normalize only shared logical events in this slice and record renderer-specific gaps explicitly.
