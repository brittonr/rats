## Why

Rats exposes typed diagnostics, semantic trees, contextual route probes, binding winner/shadow provenance, renderer capability matrices, component projections, replay receipts, and provider-neutral simulation probes. These are valuable but fragmented. Showcases and downstream applications cannot yet request one bounded component-facing explanation of current accepted behavior without reading implementation state, collecting ambient logs, or inventing renderer-specific debug panels.

Arcan's typed on-demand sidecars reinforce a useful interaction: inspect current behavior only when requested, preserve causal context, and do not turn diagnostics into authority. Rats should evaluate whether a bounded inspection projection removes real duplication across component families and maintained renderers. It must not introduce a universal reflection trait, arbitrary property bag, always-on telemetry, or a second diagnostics source. Tile already owns daemon, pipeline, worker, frame, and protocol observability; a Rats inspector used by Tile may render supplied facts or inspect component-local projections but cannot independently measure or override Tile state.

## What Changes

- Inventory diagnostics, route probes, key introspection, semantic/focus snapshots, named parts, capabilities, evidence hashes, replay receipts, and showcase debug presentation across Ratcore, Subwayrat, Meteorite, Iced, and downstream adapters.
- Classify each fact by authoritative owner, sensitivity, generation, idle cost, existing public API, renderer role, and whether a shared inspection projection would remove duplicated interpretation.
- Compare family-specific inspection views, ordinary composition helpers, a closed shared envelope, and no new abstraction before selecting any implementation direction.
- Define private bounded candidate fixtures for component/surface identity, accepted generation, state/evidence identity, named parts, focus/semantic references, action and binding provenance, renderer capabilities, typed diagnostics, and explicit omissions.
- Require inspection to be computed from already accepted projections or caller-supplied normalized facts only when requested. Observation cannot mutate state, schedule effects, authorize actions, repair generations, or add canonical counters.
- Evaluate tabs and contextual workspace/action surfaces as distinct candidate families, with Subwayrat and Meteorite presentation feasibility and Iced remaining experimental.
- Define privacy and resource limits that exclude raw user text, terminal/process output, clipboard data, paths, environment, credentials, callbacks, renderer/platform handles, arbitrary debug strings, unbounded histories, and hidden private-field existence.
- Record how Tile and other externally authoritative applications can supply or adapt their own diagnostics without Rats polling sockets, processes, frames, workers, or daemon state and without compile evidence becoming semantic proof.
- Close with promote, family-localize, defer, or reject. Any implementation requires a named bounded follow-up Cairn.

## Out of Scope

- Implementing a public inspector API, universal `Inspectable` trait, reflection system, dynamic schema, property bag, log viewer, tracing UI, profiler, metrics backend, remote diagnostics protocol, or plugin endpoint during this evaluation.
- Reading private Rust fields, callbacks, debug formatting, terminal/DOM/native handles, files, environment, processes, sockets, clocks, or renderer internals from Ratcore.
- Moving Tile diagnostics, counters, frame/pipeline observations, worker health, daemon revisions, protocol state, capture policy, or authorization into Rats.
- Recording raw input, prompt/history text, pane output, document content, clipboard data, pixels, screenshots, secrets, paths, or unrestricted errors.
- Treating inspection presence as accessibility, action eligibility, authorization, runtime health, renderer support, visual proof, or simulation evidence.
- Requiring always-on collection, polling, redraw, retained time series, or inspection state in authoritative component models.

## Impact

- **Files**: inspection inventory and decision evidence, private plain fixtures/validators if justified, renderer/application feasibility matrix, downstream authority mapping, and `docs/component-inspection-evaluation.md`.
- **Dependencies**: no tracing, reflection, serialization, async, filesystem, process, network, renderer, Tile, or platform diagnostics dependency is added to Ratcore or reusable defaults by this evaluation.
- **Compatibility**: existing diagnostic, semantic, action, key, capability, replay, and simulation APIs remain authoritative. Candidate fixtures do not alter public models or support claims.
- **Coordination**: consumes headless components, semantic accessibility, contextual actions, layered key sequences, renderer target policy, typed runtime, and deterministic simulation evidence. It does not replace any of them.
- **Testing**: inventory validation, candidate bounds/redaction/observer-neutrality, family/renderer feasibility, downstream authority negatives, metadata/dependency checks, exact decision consistency, and Cairn gates.
