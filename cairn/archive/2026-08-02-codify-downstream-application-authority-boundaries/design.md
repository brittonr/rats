## Context

Rats has three internal ownership layers:

1. Ratcore owns pure validated component/domain logic where the shared extraction gate is satisfied.
2. Subwayrat, Meteorite, and experimental Iced adapters own framework input, layout, rendering, focus APIs, and runtime lifecycle.
3. Applications own domain data, effect execution, authorization, storage, processes, network, and integration policy unless a bounded Rats model is explicitly selected as their authority.

A downstream daemon-backed application adds another distinction: its frontend may hold a complete render snapshot without owning the snapshot's canonical objects. Tile is the concrete current example. `tile-core`, `tile-protocol`, and `tile-daemon` own state that `tile-tui` adapts into Rats widgets. Completeness of the frontend snapshot does not transfer authority.

## Decisions

### 1. Treat downstream applications as consumers, not Rats architecture layers

**Choice:** Pin and inventory a clean Tile revision as concrete compatibility evidence, including which Rats crates `tile-tui` consumes and which Tile crates own identities, protocol, daemon state, policy, persistence, and effects. The inventory is documentation/test input only; no Tile manifest, source path, or type enters normal Rats dependency resolution.

**Rationale:** A real consumer exposes boundary mistakes, but making a sibling application mandatory would reverse repository ownership and break standalone builds.

### 2. Use one-way frontend adapters

**Choice:** The required pattern for externally authoritative state is:

```text
downstream snapshot/event
  -> downstream-owned frontend adapter
  -> Rats model/projection input
  -> pure Rats transition and typed intent
  -> downstream adapter adds current IDs/revisions/capabilities
  -> downstream command/authorization/effect owner
```

Rats never serializes the intermediate projection as canonical downstream state and never bypasses the final downstream validation.

**Rationale:** This preserves reusable UI behavior while keeping stale checks and effects with the actual owner.

### 3. Preserve identity domains explicitly

**Choice:** Prefer generic caller-owned IDs for reusable collections/document views where practical, or use a Rats component-local identity plus an explicit adapter mapping. A Rats role-only ID does not become a Tile `ViewId`, `ActionId`, or protocol coordinate because text or backing integers match.

Mappings are scoped, generation-aware, and one-directional at the frontend edge. Rats does not allocate, retire, persist, or repair external IDs. Compile-fail examples should demonstrate representative identity-domain separation without importing Tile into Ratcore tests.

**Rationale:** Stable identity is valuable only when its registry and lifecycle owner are clear.

### 4. Separate component intents from application commands

**Choice:** Rats reducers return component intents such as selection proposed, activate requested, focus requested, dismiss requested, or navigation requested. A downstream adapter may translate an intent into an application command only after attaching current target identity, generation/revision, source/cause, capabilities, and authorization context.

Generated code, semantic actions, pointer/key routes, inspection rows, and accessibility projections cannot store downstream callbacks or execute commands directly.

**Rationale:** UI eligibility and semantic discoverability are not authorization.

### 5. Distinguish local focus from application and platform focus

**Choice:** Rats may own roving component focus, modal traversal, and restoration inside an accepted component model. Downstream workspace focus, reveal, attention, input ownership, capture, host seat focus, and focus-steal prevention remain downstream policy. A Rats focus transition is a request or presentation fact unless the application explicitly selected that Rats model as canonical.

**Rationale:** The word “focus” spans several authority layers and cannot be represented safely by one boolean or enum conversion.

### 6. Keep persistence owner-relative

**Choice:** Rats application persistence stores only state owned by that application shell. A frontend over an external daemon does not shadow-persist canonical workspace/view/action/keymap/focus/process/recovery state. It may persist explicitly frontend-local preferences with a named owner, conflict/reset policy, and bounded association to an external stable ID if the downstream contract permits it.

Restart obtains a fresh external snapshot. Local storage never fabricates external object continuity.

**Rationale:** Shadow persistence creates split-brain recovery and stale authority.

### 7. Keep accessibility, recovery, and diagnostics controlled

**Choice:** Rats semantic trees, readers, recovery components, and inspectors are controlled components over supplied accepted state when used downstream. They emit typed navigation/recovery/inspection intents. Downstream applications retain semantic publication, reading context, protected recovery, global input routing, frame/worker/pipeline diagnostics, privacy, and action authority where those are already externally owned.

Rats may inspect component-local facts and render caller-supplied diagnostics but cannot independently poll or infer downstream private state.

**Rationale:** Observation and guidance should compose without becoming a second daemon or policy engine.

### 8. Classify optional downstream evidence honestly

**Choice:** An optional check may compile a clean pinned downstream checkout against current Rats crates when an explicit `TILE_SOURCE` or generic source variable is supplied. It must not be part of normal metadata resolution, mutate the downstream checkout, accept a dirty/unpinned source silently, or report absence/failure as passing.

Compile success proves only source compatibility for the selected revision. It does not prove behavior, support, authority correctness, product readiness, or release eligibility.

**Rationale:** Compatibility evidence is useful but weaker than integration and must remain reversible.

### 9. Make the boundary a review gate for future changes

**Choice:** Cairns that add shared identity/state, persistence, action/focus/input authority, accessibility navigation, diagnostics, code generation, jobs/processes, or protocol-like shapes must classify whether downstream callers may already own the domain and state how adapters avoid dual authority.

This is guidance and a focused source check, not a universal trait or macro requirement.

**Rationale:** Early ownership classification is cheaper than unwinding a leaked public abstraction.

## Validation strategy

- Pin current Tile revision and inventory direct Rats dependencies plus Tile authority owners from manifests/docs/source.
- Build a checked matrix of Rats-owned, renderer-owned, caller-owned, and externally authoritative facts with allowed adapter directions.
- Seed forbidden source/dependency examples: Tile import in Ratcore/reusable crates, downstream DTO in generated IR, shadow persistence, direct downstream callback, focus/semantic action treated as authorization, and diagnostics used as state.
- Add positive plain examples using caller-supplied IDs, typed intents, and explicit current-revision command translation.
- Verify ordinary metadata/builds with no sibling checkout; optionally run a clean pinned downstream compile and classify its receipt narrowly.
- Update invariant and agent guidance, run metadata/hygiene/focused checks, and validate Cairn gates.

## Risks / Trade-offs

- Rules can become Tile-specific. Phrase them in owner-relative terms and use Tile only as the concrete current case.
- Generic IDs can reduce ergonomics. Allow component-local nominal IDs plus explicit mappings where generic APIs would harm clarity.
- Optional downstream checks can become flaky or block local work. Keep them explicit, clean-revision-gated, and outside normal aggregate support claims unless separately promoted.
- Some applications intentionally use Ratcore as canonical state. Preserve that valid choice when authority is explicit and singular.
- Documentation alone can drift. Add small dependency/source checks and require affected Cairns to cite the boundary.
