# Semantic Identifiers Specification Delta

## Purpose

Defines compiler-distinct identities for Ratcore domains while preserving raw-input diagnostics, stable reference namespaces, and renderer-independent representation.

## ADDED Requirements

### Requirement: Semantic identity inventory

r[semantic_identifiers.inventory] The system MUST inventory selected public primitive ID aliases and role-bearing references before migration, including their namespace owner, producers, consumers, map/set uses, serialization contract, malformed-input policy, and compatibility surface.

#### Scenario: Similar names do not imply one namespace

r[semantic_identifiers.inventory.scenario]
- GIVEN action, item, target, panel, node, notification, activity, document, and fixture values use the same backing primitive
- WHEN the inventory classifies them
- THEN each value MUST be assigned to a proven shared namespace or an independent identity type, and rejected namespace unifications MUST remain documented.

### Requirement: Domain-specific identity representation

r[semantic_identifiers.representation] Shared identities MUST use compiler-distinct domain types with private backing representation, explicit primitive access, equality/order/hash behavior required by their collections, and transparent serialization or DTO mapping where an existing wire contract applies.

#### Scenario: Unrelated identities cannot cross implicitly

r[semantic_identifiers.representation.scenario]
- GIVEN two identifiers have identical textual backing values but belong to different domains
- WHEN a caller constructs a command, diagnostic, map lookup, or projection
- THEN the compiler MUST reject exchanging the identity types without explicit domain-erasing conversion, while each identity can still be formatted or serialized at its documented boundary.

### Requirement: Workspace identity separation

r[semantic_identifiers.workspace] Workspace, tab, and pane live identities MUST be distinct from each other and from their corresponding persisted identities, and retired identity state MUST retain entity kind without weakening existing duplicate or stale-ID validation.

#### Scenario: Workspace command rejects identity swaps

r[semantic_identifiers.workspace.scenario]
- GIVEN a workspace command requires workspace, tab, and pane live IDs
- WHEN a caller supplies a tab as the workspace, a pane as the tab, or a persisted ID in any live position
- THEN the invalid construction MUST fail at compile time or at an explicit raw conversion boundary before reducer mutation, and stale or duplicate raw data MUST still produce deterministic diagnostics.

### Requirement: Canonical action routing identity

r[semantic_identifiers.action_routing] Registry-backed descriptors, diagnostics, projections, workspace invocation, menus, and proven shell/chrome/pointer action routes MUST use one canonical `ActionId`, while menu items, chrome items, pointer targets, and local callback namespaces MUST use separate identities.

#### Scenario: Action projection preserves one identity

r[semantic_identifiers.action_routing.scenario]
- GIVEN one registered action is projected into keymap, leader, palette, menu, toolbar, help, and renderer action routes
- WHEN those projections are built and activated
- THEN they MUST preserve the same `ActionId`, MUST NOT accept an item or target ID in its place, and duplicate, missing, disabled, or conflicting actions MUST retain deterministic diagnostics.

### Requirement: Typed focus identities

r[semantic_identifiers.focus] Focus scopes and focus nodes MUST use distinct identities throughout parent/owner references, graph keys, traversal state, transitions, diagnostics, and renderer projections.

#### Scenario: Scope and node failures remain distinguishable

r[semantic_identifiers.focus.scenario]
- GIVEN a focus operation references an absent scope or absent node
- WHEN validation or traversal runs
- THEN the diagnostic MUST identify the correct identity kind, scope IDs MUST NOT be accepted as node IDs or vice versa, and the previous accepted focus state MUST remain unchanged.

### Requirement: Typed notification identities

r[semantic_identifiers.notification] Notification, activity, and notification-local action identities MUST be compiler-distinct in records, commands, diagnostics, projections, and renderer adapters.

#### Scenario: Diagnostic subjects cannot be permuted

r[semantic_identifiers.notification.scenario]
- GIVEN a notification diagnostic may reference a notification, activity, and action
- WHEN it is constructed or projected
- THEN each subject MUST occupy only its typed field, and duplicate, stale, disabled, expiry, and malformed-action behavior MUST remain deterministic.

### Requirement: Typed shared model references

r[semantic_identifiers.shared_models] Selected chrome surfaces/items, pointer targets, hierarchy nodes, knowledge documents, showcase fixtures, and their cross-record references MUST use domain identities rather than untyped primitives wherever the identity crosses a public model, reducer, projection, or adapter boundary.

#### Scenario: Reference validation uses typed keys

r[semantic_identifiers.shared_models.scenario]
- GIVEN headings, backlinks, graph edges, fixture coverage, browser support, hierarchy rows, or pointer routes reference another record
- WHEN the shared core validates and projects the data
- THEN lookups MUST use the corresponding identity type, unrelated IDs MUST NOT satisfy the reference, and unknown or duplicate raw references MUST retain deterministic diagnostics.

### Requirement: Raw input and compatibility boundary

r[semantic_identifiers.compatibility] Identity migration MUST preserve malformed external input long enough to report existing deterministic diagnostics, preserve stable serialized ID text unless a versioned migration is supplied, and document source migration for public primitive fields and constructors.

#### Scenario: Invalid payload remains diagnosable

r[semantic_identifiers.compatibility.scenario]
- GIVEN persisted, configured, fixture, or adapter input contains an empty, duplicate, unknown, or stale ID
- WHEN raw data is converted into a typed model
- THEN conversion MUST fail atomically or retain the value for validation with a stable diagnostic, MUST NOT silently normalize it into a different identity, and MUST NOT partially mutate accepted state.

### Requirement: Semantic identity boundary audit

r[semantic_identifiers.boundary] Public primitive aliases or raw fields whose primary role is identity MUST be removed from the selected Ratcore contracts or retained only with a documented generic/renderer-private/raw-ingestion exception.

#### Scenario: Primitive identity exception is explicit

r[semantic_identifiers.boundary.scenario]
- GIVEN a post-migration static audit finds a public `*Id` primitive alias or repeated raw identity field
- WHEN closeout evidence is reviewed
- THEN the field MUST either be migrated or have a named namespace, owner, reason newtyping is inappropriate, and follow-up decision rather than remaining accidentally untyped.

### Requirement: Semantic identity verification

r[semantic_identifiers.verification] The migration MUST publish type-separation, malformed-input, reference-integrity, serialization, compatibility, renderer-projection, focused package, lint, and Cairn evidence before primitive aliases are removed.

#### Scenario: Verification proves safety without erasing diagnostics

r[semantic_identifiers.verification.scenario]
- GIVEN the selected identity domains have migrated
- WHEN closeout validation runs
- THEN evidence MUST show formerly swappable arguments are compiler-distinct, raw invalid inputs still fail closed with stable diagnostics, wire text remains compatible or versioned, affected renderers consume typed projections, and remaining primitive exceptions are explicit.
