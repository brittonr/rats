## Context

Rats already has multiple inspectable seams:

- contextual action probes explain accepted, blocked, disabled, ambiguous, stale, and unhandled routes;
- layered key introspection explains winners, prefixes, shadows, source, override, and renderer capability;
- semantic snapshots expose roles, state, relations, actions, generations, and validation issues;
- headless projections expose named parts, slots, state, transitions, diagnostics, and evidence hashes;
- renderer policy exposes supported, approximated, unsupported, and unverified mappings;
- replay and deterministic simulation expose bounded evidence for selected scenarios.

These facts have different owners and evidence meanings. Combining them carelessly would create an attractive but false universal state model. The evaluation therefore tests whether a finite on-demand projection is useful without flattening authority or privacy.

## Decisions

### 1. Evaluate before exporting a contract

**Choice:** Candidate types remain private to evaluation fixtures or documentation generators. No production `Inspectable` trait, component registry, runtime sidecar, or public envelope is added by this change.

**Rationale:** Existing facts may compose adequately through ordinary helpers, and one tabs example cannot establish a general inspection vocabulary.

### 2. Inventory facts by authority and evidence role

**Choice:** Every candidate field records its authoritative source, accepted generation, sensitivity class, boundedness, idle cost, update mechanism, evidence role, and consumers. The inventory distinguishes domain state, derived projection, diagnostic, route/binding explanation, semantic accessibility, renderer capability, evidence identity, and externally supplied application fact.

**Rationale:** A state hash, diagnostic, and runtime health counter are not interchangeable merely because all can be displayed in a debug panel.

### 3. Compare family-local composition with a closed envelope

**Choice:** Evaluate at least:

1. renderer views composed directly from existing family projections;
2. family-specific inspection DTOs;
3. one closed common header plus typed family payload variants;
4. no new shared abstraction.

Reject arbitrary maps, string-keyed properties, `Any`, serde values, debug strings, callbacks, and extension blobs. A common envelope is viable only if it reduces repeated validation/presentation in at least two component families and two maintained renderer adapters.

**Rationale:** A small explicit sum type is reviewable; a generic property bag becomes hidden reflection and schema authority.

### 4. Compute inspection on demand from accepted facts

**Choice:** Inspection is a pure function over an accepted projection/snapshot plus explicitly supplied normalized context. It runs only after an inspect request and returns a bounded immutable snapshot. It does not install observers, retain histories, poll state, increment success counters, schedule redraw, or change invalidation.

No-inspection and inspection-enabled runs over the same normalized inputs must produce identical accepted state, intents, effects, diagnostics, and ordinary projection identities.

**Rationale:** Zero-idle-cost and observer neutrality prevent debugging from becoming a second runtime path.

### 5. Preserve typed provenance without raw content

**Choice:** Candidate inspection may include stable component/surface/family identity, accepted generation, state/evidence hash, action/binding/route IDs, normalized source/cause classes, named-part IDs, semantic/focus references, capability status, and typed diagnostic codes. It excludes raw model text, arbitrary error messages unless already bounded/public, terminal/document content, paths, handles, and secret-bearing values.

**Rationale:** Causal identity is useful for explaining behavior; content capture is neither required nor safe by default.

### 6. Keep accessibility and authorization separate

**Choice:** Semantic roles/actions and current action-route eligibility may be correlated by stable IDs and generations, but inspection cannot synthesize semantic nodes, grant an action, bypass contextual routing, or claim platform accessibility. A disabled or stale action remains non-invocable even if inspection can describe it.

**Rationale:** Observation is not authority.

### 7. Evaluate two families and maintained adapters

**Choice:** Use the accepted tabs headless projection and contextual workspace/action surfaces as distinct candidate families. Compare Subwayrat and Meteorite inspection presentation; Iced may provide feasibility evidence only and cannot satisfy the maintained gate.

If the overlap is only a title/generation/diagnostic list, prefer local composition. If common validation and redaction remove meaningful duplication, closeout may propose one bounded implementation Cairn.

**Rationale:** Distinct families test the vocabulary, while maintained adapters test whether sharing is real.

### 8. Preserve downstream application authority

**Choice:** A downstream application such as Tile can pass its own redacted diagnostics snapshot through an explicitly typed adapter or render it alongside Rats component inspection. Rats cannot poll Tile sockets/processes, independently derive Tile frame/worker/daemon counters, persist Tile revisions, repair Tile state, or use inspection output to authorize commands.

Tile and Rats generation/identity namespaces remain distinct. Optional downstream compile/presentation evidence is classified separately and creates no dependency from Ratcore to Tile.

**Rationale:** Tile already owns richer observability. A component inspector should compose at the frontend edge, not compete with the daemon or renderer scheduler.

### 9. Require an explicit decision

**Choice:** Closeout selects:

- **promote** a named bounded family/envelope implementation Cairn;
- **localize** inspection views to existing renderer/showcase crates;
- **defer** with missing consumer or vocabulary triggers; or
- **reject** because existing projections compose sufficiently.

Private fixtures and hashes are removed or retained only as evaluation evidence according to the decision.

**Rationale:** Evaluation success is not implicit public API approval.

## Evaluation strategy

- Build a complete fact/owner/evidence/sensitivity inventory from production APIs and docs.
- Construct bounded private tabs and workspace/action inspection examples from accepted projections only.
- Compare bytes/lines and semantic responsibilities for local helpers, family DTOs, and a closed envelope.
- Test malformed IDs/generations, stale correlated snapshots, excessive parts/actions/diagnostics, forbidden content, unknown family payload, capability gaps, and deterministic ordering.
- Compare no-inspection and inspection-requested transition receipts for observer neutrality.
- Publish Subwayrat/Meteorite/Iced and Tile/downstream feasibility without claiming mounted runtime behavior where absent.
- Run source/dependency searches and focused evaluation tests, then record the decision and exact next action.

## Risks / Trade-offs

- Existing APIs may already be sufficient. Localize rather than creating a shallow wrapper.
- Correlating snapshots from different generations can produce misleading explanations. Require exact generation/join policy or show an explicit mismatch.
- Diagnostic text can leak data even when codes are safe. Prefer stable codes and allowlisted bounded summaries.
- An inspector can perturb rendering if mounted. Distinguish pure snapshot generation from optional rendered-overlay effects and measure them only in a follow-up.
- Downstream compatibility can become a hidden support promise. Keep Tile optional, pinned when reviewed, and outside Ratcore dependencies and maintained renderer scope.
