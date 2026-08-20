## Context

The workspace has an established functional-core boundary, renderer-family/target/evidence identities, a Ratatui feature policy, typed application transitions, and downstream authority rules. Those contracts prevent many forms of coupling, but none defines a host portability claim across native OS targets and browser WASM.

Current source demonstrates why the distinction matters. Ratcore production code is in-memory, while renderer and widget packages range from backend-free Ratatui drawing to explicit Crossterm shells and ambient filesystem/process/terminal conveniences. Some host APIs are target-gated correctly, such as `web-sys` storage under WASM; others compile broadly but make Unix or process-global assumptions at runtime. Tests, examples, build scripts, and evidence harnesses legitimately use host effects but should not make production defaults appear effectful.

## Decisions

### 1. Define portability as scoped contracts, not one workspace boolean

**Choice:** Model portability by exact package profile, target identity, and evidence grade. Use separate nominal domains for host family and exact Rust target facts, and preserve the existing nominal renderer family/target/evidence domains.

**Rationale:** A renderer can run through different hosts, and a host can support several renderers. Browser WASM is not an operating system, while a Linux-hosted browser receipt is not Linux native UI evidence. One `is_portable` flag would collapse these distinctions.

### 2. Use five ownership roles

**Choice:** Classify source as pure core, reusable library, backend adapter, application shell, or evidence harness. The inventory records package-level defaults and finer slices when a package is mixed. Production, optional features, examples, tests, and build scripts are separate surfaces.

**Rationale:** `rat-image` currently contains both reusable preparation and ambient terminal conveniences; `rat-nodegraph` has a Crossterm dev dependency only for an interactive example. Package-only or dependency-name-only scans would misclassify both.

### 3. Treat ambient acquisition as the portability boundary

**Choice:** The effect inventory includes filesystem reads/writes, environment reads, process launch, network access, clipboard mechanisms, terminal acquisition/output, browser globals, clock reads, threads/executors, and concrete backend events. Pure values such as `Duration`, caller-supplied bytes, and in-memory renderer geometry are not effects.

`std::path` values and host syntax are recorded separately from filesystem I/O: adapters may own canonical `Path`/`OsString` semantics, while reusable widgets should consume structured display/insertion snapshots when path syntax affects behavior.

**Rationale:** Banning all `std` types would be noise, while allowing `std::fs` merely because it compiles on several targets would miss authority, determinism, and runtime semantics.

### 4. Keep a checked inventory of current blockers

**Choice:** Add deterministic package and effect inventories with stable identities, owner, role, source scope, target scope, default-feature status, disposition, evidence, and next action. Current violations may be recorded as non-passing migration blockers tied to dependent active Cairns. Validation checks completeness and rejects new or altered unclassified coordinates; it does not relabel known blockers as passing exemptions.

**Rationale:** The foundational change must be closable without pretending the dependent migrations already landed, but accepted debt must remain explicit, bounded, owned, and unable to expand silently.

### 5. Use narrow feature capabilities rather than a platform object

**Choice:** Capabilities are feature-specific facts such as clipboard mechanism availability, supplied terminal writer, directory snapshot generation, persistence availability, or renderer key support. Reducers consume snapshots/facts and emit typed requests/outcomes. No universal `Platform`, callback bag, service locator, runtime handle, or OS availability detector enters Ratcore.

**Rationale:** A universal object tends to become an application protocol and obscures final effect ownership. Capability-based behavior also handles terminals, remote sessions, sandboxed apps, and denied permissions better than `target_os` branching.

### 6. Make role rules executable but narrow

**Choice:** Implement plain policy values and validators in Ratcore or an equivalently pure checked tool. Add a source/dependency rail scoped to inventory-owned paths. Pure core and reusable defaults reject ambient acquisition and backend runtime features. Adapters/shells must name their target, capability, owner, diagnostics, and fallback policy. Seed fixtures prove forbidden and valid classifications.

**Rationale:** A broad grep over the whole workspace would reject legitimate tests and shells; documentation without a rail would drift.

### 7. Grade evidence monotonically

**Choice:** Define distinct compile, native-host test, native runtime smoke, and browser runtime grades. A stronger claim requires its own grade; no result is promoted from a weaker one. Cross compile, simulation, TestBackend, semantic projection, screenshot, and experimental evidence retain their own identities.

**Rationale:** This matches the existing renderer evidence policy and prevents the final matrix from turning available Linux evidence into Windows/macOS support.

### 8. Keep default compatibility and downstream authority visible

**Choice:** This change does not remove APIs. Every blocker row points to the effect or input migration and names existing compatibility ownership. Downstream snapshots enter reusable logic; intents leave it; the downstream/application shell attaches current IDs, generations, capabilities, privacy, policy, and authorization before effects.

**Rationale:** Portability is an ownership refactor, not permission for Rats to shadow application state or invent cross-platform effect policy.

## Validation strategy

- Capture package metadata/default-feature and source-effect baselines before introducing validators.
- Validate all inventory identities, roles, owners, scopes, dispositions, evidence, and dependent changes.
- Seed unknown roles, duplicate ownership, missing target scope, reusable ambient effects, transitive backend features, hidden `cfg` fallbacks, and unsupported evidence promotion.
- Check Ratcore dependencies and portability-policy source for renderer, filesystem, process, environment, clock-read, browser-global, executor, and runtime availability coupling.
- Check generated TSV/Markdown freshness and deterministic ordering.
- Run Ratcore formatting/tests, metadata, focused workspace boundary profile, quality reporting, and Cairn gates.

## Risks / Trade-offs

- Fine-grained inventory adds maintenance. Generation and stable validation should make stale rows fail rather than rely on review memory.
- A mixed package can be classified accurately without immediately being split. Dependent Cairns must still remove effectful defaults; classification alone is not portability.
- Exact target identities are intentionally narrower than user-facing OS names. Documentation needs concise summaries without widening the claim.
- Source scanning cannot prove absence of all effects or compiler correctness. Keep it as dependency/ownership evidence, complemented by tests and final direct-host receipts.
