## Context

`ratcore` already contains renderer-neutral arrangement logic, while Meteorite has a featureful docking tree, operations, renderer tests, presets, and persistence. The convergence target is not to erase renderer-specific UI code; it is to ensure both renderer stacks apply equivalent docking intents to a shared logical core and receive equivalent logical outcomes.

## Decisions

### 1. Put logical docking semantics in `ratcore`

**Choice:** Move or mirror panel identity, split ratios, tab grouping, focus, constraints, validation, and operation outcomes into a pure `ratcore` core.

**Rationale:** Shared semantics belong in the workspace functional core so Meteorite and Subwayrat can prove parity without depending on each other's renderer code.

### 2. Keep renderer hit-testing and visuals outside the core

**Choice:** Let Meteorite own drag/drop hit-testing, DOM layout details, and visual affordances; let Subwayrat own keyboard shell behavior, terminal regions, and text rendering.

**Rationale:** Renderer shells need different input and rendering mechanics. The shared contract is the logical layout state and operation result.

### 3. Preserve existing Meteorite persisted layouts through migration

**Choice:** Support existing presets and persisted layouts through compatibility conversion where safe, and return deterministic diagnostics plus fallback behavior where conversion is not safe.

**Rationale:** Convergence should not strand existing layouts or silently reinterpret invalid state.

### 4. Prove parity with equivalent intent tests

**Choice:** Add tests that apply equivalent intents through Meteorite and Subwayrat adapters, then compare shared logical output rather than renderer geometry.

**Rationale:** Geometry may differ by renderer constraints. The important invariant is equivalent panel tree, tab membership, focus, and constraints.

## Risks / Trade-offs

- The shared core may initially support fewer layout affordances than Meteorite. Unsupported affordances should be explicit diagnostics, not silent behavior loss.
- Persistence migration can become broad. Keep the first slice to current presets and one persisted schema path before expanding.
