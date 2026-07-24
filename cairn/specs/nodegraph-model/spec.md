# Nodegraph Model Specification

## Purpose

Defines the `nodegraph-model` capability.

## Requirements

### Requirement: Graph-owned port reconciliation

r[rat_nodegraph.port_reconciliation] The graph MUST reconcile a node's input or output ports through one aggregate operation that preserves node-port vectors, monotonic ids, the port-owner index, and incident-edge validity.

#### Scenario: Port set changes safely

r[rat_nodegraph.port_reconciliation.scenario.change]
- GIVEN an existing node has uniquely labelled typed ports and incident edges
- WHEN valid requested port specs add, remove, reorder, or change typed labels
- THEN unchanged label/type pairs MUST preserve ids and edges, new labels MUST receive fresh ids, deleted ports and type-changed-port edges MUST be removed, and every retained/new port MUST have the correct owner.

#### Scenario: Invalid reconciliation is atomic

r[rat_nodegraph.port_reconciliation.scenario.reject]
- GIVEN the node is missing, labels are duplicate or ambiguous, or fresh ids cannot be allocated
- WHEN reconciliation is planned
- THEN it MUST fail before changing ports, owners, edges, or allocator state.

### Requirement: Pure port reconciliation plan

r[rat_nodegraph.port_reconciliation.plan] Non-trivial port matching, allocation, and cleanup classification MUST be a pure deterministic function over existing ports, requested specs, direction, and next-id state.

#### Scenario: Plan is testable without graph mutation

r[rat_nodegraph.port_reconciliation.plan.scenario.pure]
- GIVEN explicit existing ports and requested specs
- WHEN planning runs
- THEN it MUST return an ordered replacement and cleanup plan or a stable error without reading or mutating ambient state.

### Requirement: Thin reconciliation apply shell

r[rat_nodegraph.port_reconciliation.apply] The graph mutation shell MUST apply only a complete validated plan to the selected node vector, port-owner index, incident edges, and allocator.

#### Scenario: New port participates in graph operations

r[rat_nodegraph.port_reconciliation.apply.scenario.owner]
- GIVEN reconciliation adds a new output port
- WHEN a compatible edge is added from that port
- THEN graph direction, ownership, compatibility, and DAG checks MUST operate normally without missing-owner failure.

### Requirement: Port reconciliation verification

r[rat_nodegraph.port_reconciliation.verification] Reconciliation MUST have paired positive and negative tests and package-level formatting, test, lint, and lifecycle evidence.

#### Scenario: Closeout evidence is bounded

r[rat_nodegraph.port_reconciliation.verification.scenario.closeout]
- GIVEN the change is prepared for downstream vendoring
- WHEN closeout runs
- THEN evidence MUST identify the exact tested package and immutable source revision and MUST NOT claim application-level workflow correctness.
