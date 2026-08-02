# Virtualized Collections Specification

## Purpose

Defines renderer-neutral lazy collection materialization, identity preservation, and measurement-driven viewport projections without creating a universal data model or layout engine.

## Requirements

### Requirement: Virtualization source adoption
r[virtualized_collections.source_adoption] The system MUST record reviewed Flutter sliver and Qt model/view revisions or documentation snapshots, licenses, adopted concepts, rejected runtime/framework coupling, copied regions if any, and attribution obligations.

#### Scenario: Source concepts have immutable provenance
r[virtualized_collections.source_adoption.scenario]
- GIVEN implementation behavior is described as copied or adapted from Flutter or Qt
- WHEN provenance is reviewed
- THEN immutable source identity, license, copied regions and notices, and rejected renderer/runtime assumptions MUST be recorded.

### Requirement: Collection behavior inventory
r[virtualized_collections.inventory] The system MUST inventory ordering, viewport, measurement, materialization, anchor, active/selection, and update behavior and classify each responsibility as shared pure logic, domain-owned ordering, renderer-owned measurement/scrolling, or unsupported.

#### Scenario: Renderer measurement is not mistaken for shared state
r[virtualized_collections.inventory.scenario]
- GIVEN a behavior reads DOM/native/terminal measurements or performs physical scrolling
- WHEN the inventory classifies it
- THEN it MUST remain renderer-owned even when its checked numeric result becomes an input to pure projection.

### Requirement: Uniform viewport compatibility
r[virtualized_collections.compatibility] The generalized projection MUST preserve accepted existing uniform-row viewport behavior and fixture evidence unless an intentional compatibility migration is recorded.

#### Scenario: Generalization does not regress the simple path
r[virtualized_collections.compatibility.scenario]
- GIVEN an existing valid uniform-row viewport request is represented through the generalized projection
- WHEN compatibility evidence is compared
- THEN cursor, visible range, selection, page movement, diagnostics, and accepted fixture hashes MUST remain equivalent or each intentional change MUST be documented and re-evidenced.

### Requirement: Stable ordered collection snapshots
r[virtualized_collections.snapshot] The system MUST consume immutable generation-checked ordered snapshots of stable domain item identities and MUST preserve domain identity separation rather than requiring one interchangeable global collection-item ID.

#### Scenario: Ambiguous snapshot fails atomically
r[virtualized_collections.snapshot.scenario]
- GIVEN a complete or incremental snapshot has duplicate identities, stale generation, unknown move/remove targets, ambiguous domain mapping, or invalid order
- WHEN validation runs
- THEN it MUST reject the candidate atomically and preserve the previous accepted snapshot with deterministic diagnostics.

### Requirement: Checked viewport measurements
r[virtualized_collections.measurements] The system SHALL accept explicit renderer-supplied viewport constraints, optional uniform extent, per-item measured extents, positive estimate for unknown items, bounded overscan, measurement generation, and request limits through validated values.

#### Scenario: Invalid measurements fail closed
r[virtualized_collections.measurements.scenario]
- GIVEN measurements or constraints are zero where positive is required, negative, non-finite, overflowing, duplicated, stale, for unknown items, or exceed policy limits
- WHEN request validation runs
- THEN no materialization plan MUST be produced and deterministic diagnostics MUST identify the rejected inputs.

### Requirement: Pure materialization plan
r[virtualized_collections.materialization] The system MUST compute ordered visible and overscan item identities, logical offsets/extents, estimated before/after extent, anchor metadata, and optional scroll request/correction from snapshots and measurements without constructing rendered children or performing physical scrolling.

#### Scenario: Variable measurements preserve an anchor
r[virtualized_collections.materialization.scenario]
- GIVEN estimated items before an anchor receive accepted measured extents
- WHEN the materialization plan is recomputed
- THEN it MUST return a deterministic correction according to anchor policy so the renderer can preserve the anchor reference point without Ratcore invoking a scroll API.

### Requirement: Identity-based active and selection preservation
r[virtualized_collections.identity_state] Accepted insert, remove, move, reorder, filter-result replacement, and reset operations MUST preserve valid anchor, active, and selected item identities and apply explicit deterministic repair policy for removed or ineligible identities.

#### Scenario: Reorder does not select by stale index
r[virtualized_collections.identity_state.scenario]
- GIVEN selected and active items survive at different indices after reorder or filtering
- WHEN the new snapshot is accepted
- THEN their identities MUST remain selected and active, while removed, disabled, or absent identities MUST be repaired or diagnosed by policy rather than targeting the old numeric positions.

### Requirement: Flat table virtualization pilot
r[virtualized_collections.table_pilot] The system SHALL adapt one Subwayrat and one Meteorite table path to shared snapshot, measurement, materialization, anchor, and identity-state behavior while keeping data content, row measurement, renderer layout, and physical scrolling local.

#### Scenario: Table adapters share identity outcomes
r[virtualized_collections.table_pilot.scenario]
- GIVEN equivalent table order, active/selected identities, and normalized measurement inputs
- WHEN both adapters request a materialization plan
- THEN requested identities, anchor/selection outcomes, scroll metadata, and diagnostics MUST agree; differing actual renderer measurements MAY produce different windows with an explicit reason.

### Requirement: Flattened tree virtualization pilot
r[virtualized_collections.tree_pilot] The system SHALL adapt existing pure flattened tree order to shared materialization and identity repair and SHALL project level, position, set size, selected, expanded, disabled, and offscreen-support metadata into the semantic tree.

#### Scenario: Tree expansion preserves surviving identity
r[virtualized_collections.tree_pilot.scenario]
- GIVEN expansion or collapse changes the flattened visible order
- WHEN the snapshot and materialization plan update
- THEN surviving active/selected/anchor node identities MUST be preserved, removed descendants MUST follow repair policy, and collection semantics and diagnostics MUST match the accepted order.

### Requirement: Virtualization evidence
r[virtualized_collections.evidence] The system SHOULD publish deterministic normalized materialization and replay evidence containing collection/measurement generation, ordered requested identities, anchor/selection state, scroll metadata, diagnostics, and hashes separately from pixel or terminal-cell output.

#### Scenario: Different units do not create false pixel parity
r[virtualized_collections.evidence.scenario]
- GIVEN terminal and DOM adapters use different coordinate units or measured extents
- WHEN parity evidence is evaluated
- THEN it MUST compare shared identity and invariant outcomes and MUST NOT require or claim identical physical windows without equivalent normalized inputs.

### Requirement: Virtualization framework boundary
r[virtualized_collections.boundary] Collection snapshot validation, measurement validation, materialization, correction, and identity repair in Ratcore MUST remain pure bounded in-memory behavior without Flutter, Qt, Dioxus, DOM, Ratatui, native layout, text measurement, scroll handles, async loading, cache backend, filesystem, clock, or executor dependencies.

#### Scenario: Materialization runs without rendering
r[virtualized_collections.boundary.scenario]
- GIVEN an ordered snapshot and checked measurement request
- WHEN materialization executes
- THEN output MUST contain only identities, logical projection data, and diagnostics without mounting items, measuring text, fetching data, or scrolling a renderer.

### Requirement: Virtualized collection verification
r[virtualized_collections.verification] The table/tree pilot MUST have paired compatibility, snapshot, measurement, materialization, identity-repair, semantics, adapter, evidence, framework-boundary, focused package, and dependency-direction checks before acceptance.

#### Scenario: Verification preserves renderer-specific measurement truth
r[virtualized_collections.verification.scenario]
- GIVEN pure normalized projections pass but one renderer lacks variable-measurement, scrolling, offscreen semantics, or runtime evidence
- WHEN closeout is reviewed
- THEN shared-core evidence MAY be accepted while the renderer capability MUST remain partial, missing, unsupported, or untested with a reason.
