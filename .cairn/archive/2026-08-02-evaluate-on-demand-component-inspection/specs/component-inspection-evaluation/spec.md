# On-Demand Component Inspection Evaluation Specification

## Purpose

Defines the inventory, safety, consumer, downstream-authority, and decision evidence required before Rats adds any shared on-demand component inspection projection.

## ADDED Requirements

### Requirement: Component inspection fact inventory

r[component_inspection.inventory] The evaluation MUST inventory current component projections, diagnostics, semantic/focus snapshots, action routes, key introspection, named parts, capabilities, hashes, replay/simulation facts, renderer views, and downstream diagnostic adapters with one authoritative owner, generation, sensitivity, idle cost, evidence role, consumers, and next action.

#### Scenario: Displayable facts do not become one authority

r[component_inspection.inventory.scenario]
- GIVEN accepted state, diagnostics, route provenance, semantic metadata, capability status, evidence hashes, and runtime observations can all appear in an inspector
- WHEN the inventory is validated
- THEN their authority and evidence roles MUST remain distinct, unsupported or sensitive facts MUST remain explicit, and no diagnostic, hash, or observation MAY be classified as canonical mutation authority merely because it is displayable.

### Requirement: Inspection alternatives gate

r[component_inspection.alternatives] The evaluation MUST compare direct renderer composition, ordinary shared helpers, family-specific inspection DTOs, a closed common-header/typed-family envelope, and no new abstraction against the same duplication, validation, privacy, API, dependency, and review costs.

#### Scenario: Reflection is not selected for convenience

r[component_inspection.alternatives.scenario]
- GIVEN existing typed projections can be composed with small local helpers
- WHEN alternatives are compared
- THEN the result MUST localize or reject a shared inspector and MUST NOT introduce a universal trait, arbitrary property map, `Any`, dynamic value, debug-string schema, or extension payload solely to normalize display code.

### Requirement: Private bounded inspection candidate

r[component_inspection.candidate] The evaluation MAY define private plain fixtures for component/surface/family identity, accepted generation, state/evidence identity, named parts, focus/semantic references, action/binding/route provenance, renderer capability status, typed diagnostics, explicit omissions, and closed family payloads, but MUST NOT expose them as a production API.

#### Scenario: Stale correlated facts fail visibly

r[component_inspection.candidate.scenario]
- GIVEN candidate focus, semantics, action route, binding, or component facts have missing references or incompatible generations
- WHEN a candidate inspection snapshot is assembled
- THEN validation MUST reject it or represent the mismatch explicitly in bounded typed form, MUST preserve previous accepted fixtures, and MUST NOT fabricate a coherent current explanation.

### Requirement: Inspection privacy and resource bounds

r[component_inspection.privacy_bounds] Candidate inspection MUST use finite item, depth, and text limits plus an allowlist excluding raw input, prompt/history/document/terminal/process output, clipboard, pixels, paths, environment, credentials, handles, callbacks, arbitrary debug strings, and inference of unapproved private-field existence.

#### Scenario: Sensitive diagnostics cannot enter inspection indirectly

r[component_inspection.privacy_bounds.scenario]
- GIVEN an existing error or downstream fact contains raw text, output, a path, environment value, secret, handle, oversized detail, or unknown metadata
- WHEN inspection projection is evaluated
- THEN the value MUST be omitted, redacted, or rejected under explicit policy with a stable content-free diagnostic and MUST NOT alter accepted component behavior.

### Requirement: Inspection is on-demand and observer-neutral

r[component_inspection.on_demand] Candidate inspection MUST be derived only on explicit request from already accepted projections and caller-supplied normalized facts without polling, retained histories, installed observers, canonical success counters, timers, effects, or ordinary invalidation changes.

#### Scenario: Inspection presence does not change behavior

r[component_inspection.on_demand.scenario]
- GIVEN identical initial state and normalized interaction history
- WHEN one run does not request inspection and another derives bounded inspection snapshots
- THEN accepted state, typed intents, effects, diagnostics, transition ordering, invalidation, and ordinary projection identities MUST remain identical.

### Requirement: Multi-family and maintained-renderer gate

r[component_inspection.family_matrix] Promotion MUST require at least two component families with meaningful common validation/presentation needs and maintained Subwayrat and Meteorite feasibility evidence; experimental Iced evidence MUST remain separate and cannot satisfy the gate.

#### Scenario: One inspected component cannot justify a generic contract

r[component_inspection.family_matrix.scenario]
- GIVEN tabs can expose a title, generation, and diagnostics but another family has no matching need
- WHEN promotion is considered
- THEN the evaluation MUST localize or defer, MUST NOT treat two renderers of one shallow fixture as proof of a reusable inspection vocabulary, and MUST preserve reasoned renderer gaps.

### Requirement: Downstream diagnostics authority boundary

r[component_inspection.downstream_authority] A downstream application such as Tile MAY supply a bounded typed diagnostics snapshot or render it alongside Rats component-local inspection, but Rats MUST NOT independently poll, derive, persist, repair, or authorize the application's daemon, protocol, frame, pipeline, worker, process, capture, or revision state.

#### Scenario: Rats inspector cannot compete with Tile observability

r[component_inspection.downstream_authority.scenario]
- GIVEN Tile owns daemon, renderer, frame, pipeline, worker, protocol, privacy, and authorization diagnostics
- WHEN a Tile frontend uses a Rats component or inspection presentation
- THEN Tile facts MUST remain caller-supplied and Tile-owned, identity/generation namespaces MUST stay distinct, inspection MUST NOT affect Tile scheduling or authorization, and optional downstream compile/presentation evidence MUST NOT become Rats semantic or runtime proof.

### Requirement: Inspection does not grant accessibility or action authority

r[component_inspection.accessibility_authority] Inspection MAY correlate current typed semantic, focus, action, route, and binding references only under explicit generation rules and MUST NOT synthesize accessibility nodes, invoke actions, move platform focus, bypass contextual routing, or satisfy platform accessibility evidence.

#### Scenario: Described disabled action remains disabled

r[component_inspection.accessibility_authority.scenario]
- GIVEN inspection explains a disabled, stale, blocked, unsupported, or unhandled semantic action
- WHEN a user or adapter selects the inspection row
- THEN the inspection projection alone MUST emit no application effect or accepted route and normal semantic/contextual generation and authorization gates MUST still apply.

### Requirement: Explicit component inspection decision

r[component_inspection.decision] Closeout MUST record promote, family-localize, defer, or reject with measured duplication, selected or rejected vocabulary, consumers, privacy bounds, downstream authority, compatibility, dependencies, and a named follow-up or stopping condition.

#### Scenario: Evaluation cannot publish an inspector implicitly

r[component_inspection.decision.scenario]
- GIVEN private fixtures and feasibility matrices pass
- WHEN the evaluation closes
- THEN promotion MUST open a bounded implementation Cairn, localization MUST name renderer owners, and defer/reject MUST leave no public inspector API, runtime registry, observer, property bag, or support claim.

### Requirement: Component inspection dependency boundary

r[component_inspection.boundary] The evaluation MUST NOT add tracing, reflection, serialization/dynamic-value, filesystem, process, network, async, clock, renderer, Tile, plugin, or platform diagnostics dependencies to Ratcore or reusable defaults.

#### Scenario: Downstream review creates no source dependency

r[component_inspection.boundary.scenario]
- GIVEN Tile or another application is reviewed for compatibility
- WHEN metadata and source boundaries are checked
- THEN Ratcore and reusable crates MUST build without the sibling checkout and no downstream type, handle, protocol, or build step MAY enter the candidate evaluation contract.

### Requirement: Component inspection evaluation verification

r[component_inspection.verification] Closeout MUST publish inventory, alternatives, candidate, privacy, observer-neutrality, family/renderer, downstream, accessibility/action, decision, dependency, and Cairn evidence without claiming implementation.

#### Scenario: Inspection evidence remains correctly scoped

r[component_inspection.verification.scenario]
- GIVEN private inspection fixtures and hashes are deterministic
- WHEN evidence is summarized
- THEN it MAY prove the evaluated pure facts only and MUST NOT claim mounted inspector UX, runtime health, visual fidelity, accessibility, authorization, external diagnostics correctness, or production support.
