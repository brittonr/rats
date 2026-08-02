# Typed Docking Identifiers Specification Delta

## Purpose

Defines canonical panel, docking-node, legacy-zone, insertion-position, and split-ratio types across shared docking models and renderer adapters while preserving persisted layouts.

## ADDED Requirements

### Requirement: Docking identity inventory

r[typed_docking_identifiers.inventory] The system MUST inventory panel, shell-panel, docking-node, fixed-zone, legacy-name, drag-target, insertion-index, ratio, operation, map-key, diagnostic, and persisted fields before migration and assign each to a documented semantic namespace and owner.

#### Scenario: Docking namespaces remain explicit

r[typed_docking_identifiers.inventory.scenario]
- GIVEN multiple docking values use string or integer backing primitives
- WHEN the inventory is reviewed
- THEN panel identity, tree-node identity, legacy-zone naming, drag-affordance identity, action identity, insertion position, and serialized raw fields MUST be distinguished rather than unified by spelling or representation alone.

### Requirement: Canonical docking identity model

r[typed_docking_identifiers.identity_model] Ratcore MUST own opaque canonical `PanelId` and `DockNodeId` types, renderer adapters MUST use those identities for shared docking semantics, and legacy fixed-zone names MUST use a separate `LegacyZoneName` at migration boundaries.

#### Scenario: Panel and node arguments cannot be swapped

r[typed_docking_identifiers.identity_model.scenario]
- GIVEN a docking command targets one panel and one layout node
- WHEN a caller constructs the command or updates a typed map
- THEN a panel ID MUST NOT be accepted in the node position or a node/legacy name in the panel position, and wrong node variants found after lookup MUST fail with deterministic diagnostics before mutation.

### Requirement: Typed shell and drag docking routes

r[typed_docking_identifiers.shell_drag] Shared window shells and drag/resize commit operations MUST reuse canonical panel and docking-node identities while retaining distinct affordance-target, tab/destination, and action namespaces where they do not identify panels or nodes.

#### Scenario: Drag commit preserves identity domains

r[typed_docking_identifiers.shell_drag.scenario]
- GIVEN a drag session identifies an affordance target and proposes docking a panel into a node
- WHEN preview and commit are built
- THEN the target, panel, and node MUST retain distinct types, the accepted operation MUST preserve the canonical panel/node IDs, and stale or mismatched values MUST leave the layout unchanged.

### Requirement: Canonical non-collapsing split ratio

r[typed_docking_identifiers.ratio] Shared split creation and splitter-resize commits MUST use one validated ratio type that rejects denominator zero, edge-collapse, non-finite, negative, and overfull inputs and supports explicit checked conversion from supported legacy numeric representations.

#### Scenario: Invalid ratio fails before layout mutation

r[typed_docking_identifiers.ratio.scenario]
- GIVEN a ratio is zero, one, outside the unit interval, NaN, infinite, or has an invalid exact denominator
- WHEN a split or resize operation converts and applies it
- THEN conversion MUST return a deterministic diagnostic, the previous accepted layout MUST remain unchanged, and split and resize paths MUST NOT apply divergent fallback rules.

### Requirement: Typed docking insertion positions

r[typed_docking_identifiers.insertion_index] Public tab/panel insertion and reorder operations MUST use an opaque checked position type and centralize conversion between persisted/public integers and internal `usize` indexing with an explicit reject, clamp, or append policy.

#### Scenario: Oversized insertion position follows named policy

r[typed_docking_identifiers.insertion_index.scenario]
- GIVEN a persisted or renderer request supplies an insertion position larger than the target collection or host index representation
- WHEN conversion and operation validation run
- THEN overflow MUST be rejected deterministically and an in-range oversized position MUST follow the operation's documented clamp/append policy without unchecked casts.

### Requirement: Docking persistence conversion

r[typed_docking_identifiers.persistence] Persisted Meteorite layouts and presets MUST use explicit versioned DTO conversion or equivalent serialization adapters that preserve accepted identifier text and ratio semantics, validate all references atomically, and keep storage dependencies outside Ratcore.

#### Scenario: Existing preset restores through typed identities

r[typed_docking_identifiers.persistence.scenario]
- GIVEN a supported existing preset contains valid legacy panel/node strings and ratios
- WHEN it is decoded and converted into typed shared docking state
- THEN the same logical layout MUST be restored, while duplicate IDs, unknown references, invalid ratios, corrupt data, or unsupported versions MUST return deterministic migration diagnostics without partial state replacement.

### Requirement: Flexible docking adapter

r[typed_docking_identifiers.flexible_adapter] Flexible Meteorite layout content, operations, caches, builders, floating state, and integration maps MUST use canonical panel/node identities and separate legacy names after ingestion.

#### Scenario: Flexible operations preserve canonical identities

r[typed_docking_identifiers.flexible_adapter.scenario]
- GIVEN a flexible operation moves, reorders, docks, floats, focuses, resizes, or restores a panel
- WHEN the operation crosses its adapter boundary
- THEN its panel, node, and insertion identities MUST remain canonical and wrong-domain values MUST be rejected before mutation.

### Requirement: Legacy docking adapter

r[typed_docking_identifiers.legacy_adapter] Legacy fixed-zone layouts, panel configurations, drag/drop results, and presets MUST use typed panel and legacy-zone identities internally or remain explicitly raw only inside versioned DTO decoding.

#### Scenario: Adapters converge on shared identity

r[typed_docking_identifiers.adapters.scenario]
- GIVEN equivalent legacy and flexible operations move, reorder, dock, float, focus, resize, or restore the same panel
- WHEN adapters apply them through shared contracts
- THEN equivalent canonical panel identity, logical destination, accepted layout, and diagnostics MUST result without comparing unrelated raw strings.

### Requirement: Primitive docking boundary audit

r[typed_docking_identifiers.boundary] Post-ingestion docking models, maps, operation payloads, results, errors, and shared adapter seams MUST NOT use raw strings for panel/node/legacy-name identity or duplicate unchecked split-ratio types unless an explicit raw DTO exception is documented.

#### Scenario: Remaining primitive is classified

r[typed_docking_identifiers.boundary.scenario]
- GIVEN a closeout audit finds a raw docking identity or ratio primitive
- WHEN evidence is reviewed
- THEN the value MUST be migrated or identified as a versioned raw DTO/renderer-private field with owner, conversion point, validation, and removal or retention rationale.

### Requirement: Docking identity compatibility

r[typed_docking_identifiers.compatibility] The migration MUST publish source compatibility and persisted-schema guidance, preserve existing accepted layouts or supply a versioned migration, and coordinate durable DTO ownership without adding storage I/O to Ratcore.

#### Scenario: Compatibility failure remains visible

r[typed_docking_identifiers.compatibility.scenario]
- GIVEN a caller or stored layout cannot be converted without semantic loss
- WHEN migration is attempted
- THEN the system MUST report the incompatible field and recovery path, retain the prior accepted state or source bytes, and MUST NOT silently coerce panel, node, legacy-name, ratio, or insertion values.

### Requirement: Typed docking verification

r[typed_docking_identifiers.verification] The change MUST publish type-separation, ratio-boundary, insertion-conversion, persisted-round-trip, migration-failure, adapter-parity, focused package, lint, and Cairn evidence before primitive docking aliases are removed.

#### Scenario: Verification proves logical and storage safety

r[typed_docking_identifiers.verification.scenario]
- GIVEN shared and renderer docking models have migrated
- WHEN closeout validation runs
- THEN evidence MUST show compiler-distinct identities, one ratio invariant, atomic preset conversion, equivalent shared logical operations, explicit remaining raw boundaries, and no silent layout or snapshot drift.
