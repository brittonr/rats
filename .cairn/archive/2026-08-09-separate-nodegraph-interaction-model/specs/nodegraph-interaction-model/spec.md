# Nodegraph Interaction Model Specification Delta

## Purpose

Defines a pure node-graph interaction reducer and separates semantic state from Ratatui renderer state and application authority.

## ADDED Requirements

### Requirement: Nodegraph ownership inventory

r[nodegraph_interaction.inventory] The system MUST inventory graph data, interaction state, renderer state, caches, pointer facts, traversal, action proposals, graph validation, and application authority before extraction.

#### Scenario: Every mixed field receives one owner

r[nodegraph_interaction.inventory.scenario]
- GIVEN `NodeGraphState` combines semantic and renderer fields
- WHEN the inventory classifies the state
- THEN every field and handler branch MUST have one canonical owner, migration action, compatibility impact, and evidence plan.

### Requirement: Explicit nodegraph interaction model

r[nodegraph_interaction.model] The pure model MUST bind an accepted graph generation to selected identities, focused identity, selected edge, finite wiring state, and bounded interaction policy without renderer geometry or handles.

#### Scenario: Stale graph facts preserve interaction state

r[nodegraph_interaction.model.scenario]
- GIVEN a message refers to a stale generation or an unknown node, port, or edge
- WHEN the model processes the message
- THEN it MUST preserve the last accepted state and return a deterministic diagnostic without guessing a replacement identity.

### Requirement: Pure nodegraph interaction reducer

r[nodegraph_interaction.reducer] The reducer MUST process semantic selection, focus, wiring, cancellation, traversal, graph replacement, action proposal, and result messages through deterministic accepted or preserved transitions.

#### Scenario: Wiring commit returns a proposal

r[nodegraph_interaction.reducer.scenario]
- GIVEN a valid wiring source and current compatible target facts
- WHEN wiring commit occurs
- THEN the reducer MUST close or preserve the session by policy and return an edge-creation proposal without mutating graph topology.

### Requirement: Explicit nodegraph interaction policy

r[nodegraph_interaction.policy] The system MUST document selection, focus, wiring, cancellation, traversal, replacement, drag proposal, graph validation result, and identity repair policy before migration.

#### Scenario: Existing handler behavior is not selected implicitly

r[nodegraph_interaction.policy.scenario]
- GIVEN current key, pointer, drag, and render paths differ in ordering or repair
- WHEN shared local policy is selected
- THEN tests and evidence MUST name each API, action-order, focus, selection, or interaction change.

### Requirement: Nodegraph interaction projection

r[nodegraph_interaction.projection] A pure projection MUST derive traversal order, selected and focused facts, wiring state, eligible actions, bounded semantic candidates, and semantic output from graph and interaction state.

#### Scenario: Render cache does not own traversal

r[nodegraph_interaction.projection.scenario]
- GIVEN renderer caches are empty or stale
- WHEN traversal or semantic output is required
- THEN accepted behavior MUST derive from the pure projection and MUST NOT depend on a render-time tab-order cache.

### Requirement: Separate nodegraph renderer state

r[nodegraph_interaction.renderer_state] Area, viewport, physical coordinate conversion, bounds, hit maps, pointer capture, drag samples, and render caches MUST remain renderer-owned and separate from graph and semantic interaction state.

#### Scenario: Render cannot mutate semantic state

r[nodegraph_interaction.renderer_state.scenario]
- GIVEN accepted graph and interaction state enter rendering
- WHEN area, viewport, bounds, and hit caches update
- THEN rendering MUST NOT change selection, focus, wiring, selected edge, graph topology, or application state.

### Requirement: Generation-bound nodegraph adapter

r[nodegraph_interaction.adapter] Physical key, pointer, drag, box-selection, and edge-hit adapters MUST validate and convert renderer facts into bounded generation-bound semantic messages before reducer dispatch.

#### Scenario: Invalid physical route fails closed

r[nodegraph_interaction.adapter.scenario]
- GIVEN coordinates are outside, capture is missing, conversion fails, hit identity is unknown, input exceeds bounds, or generation is stale
- WHEN the adapter processes the event
- THEN it MUST emit one rejected diagnostic or no message and MUST preserve graph and interaction state.

### Requirement: Nodegraph graph and application authority

r[nodegraph_interaction.authority] Graph mutation proposals MUST remain subject to current graph topology validation and caller-owned application validation, authorization, persistence, and effect execution.

#### Scenario: Rejected proposal causes no partial mutation

r[nodegraph_interaction.authority.scenario]
- GIVEN graph validation or the application rejects an edge, move, delete, selection, or activation proposal
- WHEN the result returns to the interaction path
- THEN the caller MUST leave no partial graph or application mutation and MUST use a typed result message for follow-up interaction state.

### Requirement: Nodegraph compatibility boundary

r[nodegraph_interaction.compatibility] The migration MUST provide a documented path from combined `NodeGraphState` and handler APIs to separate graph, interaction, renderer, and intent owners.

#### Scenario: Compatibility does not preserve view-time mutation

r[nodegraph_interaction.compatibility.scenario]
- GIVEN an existing caller uses combined state and direct handlers
- WHEN it migrates through a compatibility adapter
- THEN accepted behavior MUST use the reducer, and the adapter MUST NOT retain render-time selection, focus, wiring, or topology mutation.

### Requirement: Bounded nodegraph promotion

r[nodegraph_interaction.promotion] The first pure interaction model MUST remain in `rat-nodegraph` until a second real consumer and a follow-up Cairn justify Ratcore promotion.

#### Scenario: Local purity is not cross-renderer parity

r[nodegraph_interaction.promotion.scenario]
- GIVEN the Ratatui extraction passes
- WHEN shared renderer status is evaluated
- THEN the system MUST require another consumer and direct adapter evidence before it claims a Ratcore headless nodegraph family.

### Requirement: Nodegraph interaction verification

r[nodegraph_interaction.verification] The extraction MUST publish inventory, policy, model, reducer, projection, renderer-state, adapter, authority, compatibility, focused package, lint, and dependency evidence.

#### Scenario: Action count does not prove ownership separation

r[nodegraph_interaction.verification.scenario]
- GIVEN handlers return typed actions
- WHEN completion is evaluated
- THEN the change MUST remain incomplete if rendering can mutate semantic state or if graph-changing proposals bypass current validation and caller authority.
