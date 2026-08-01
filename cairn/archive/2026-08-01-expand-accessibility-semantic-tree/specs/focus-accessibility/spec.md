# Focus Accessibility Specification Delta

## Purpose

Extends the shared focus model with a renderer-neutral accessibility semantic tree and truthful renderer adapters.

## ADDED Requirements

### Requirement: Renderer-neutral semantic tree
r[accessibility_semantics.tree] The system MUST project accepted UI state into a renderer-neutral semantic tree with stable node identity, surface root, parent and order, role, name, description, value, state, relations, collection metadata, available actions, and live-announcement metadata for both focusable and non-focusable nodes.

#### Scenario: Composite semantics include descriptive content
r[accessibility_semantics.tree.scenario]
- GIVEN an accepted dialog/menu or tree projection contains labels, descriptions, disabled actions, selected or expanded items, and non-focusable descriptive nodes
- WHEN its semantic tree is built
- THEN the tree MUST preserve stable identity, hierarchy, order, roles, names, relationships, collection metadata, states, and eligible actions without DOM, terminal, or native accessibility objects.

### Requirement: Bounded semantic vocabulary
r[accessibility_semantics.vocabulary] The system MUST define and validate a bounded renderer-neutral role, state, property, relation, and action vocabulary with explicit renderer support, fallback, or unsupported metadata.

#### Scenario: Unsupported mapping remains visible
r[accessibility_semantics.vocabulary.scenario]
- GIVEN a semantic role, state, relation, or action is malformed, contradictory, unknown, or unsupported by a renderer target
- WHEN projection or adapter validation runs
- THEN it MUST return a deterministic diagnostic or explicit fallback and MUST NOT silently claim native, web, or terminal support.

### Requirement: Semantic tree validation
r[accessibility_semantics.validation] The system MUST reject duplicate node IDs, missing or multiple invalid roots, parent or relation cycles, missing references, malformed values, incompatible role/state/action combinations, and focus mappings to rejected semantic nodes atomically.

#### Scenario: Invalid semantic graph preserves accepted output
r[accessibility_semantics.validation.scenario]
- GIVEN a candidate semantic snapshot contains a duplicate, cycle, dangling relation, invalid range, incompatible action, or stale focus reference
- WHEN validation runs
- THEN the previous accepted semantic snapshot MUST remain unchanged and ordered deterministic diagnostics MUST identify the rejected records.

### Requirement: Generation-checked semantic updates
r[accessibility_semantics.incremental_updates] The system SHALL support complete semantic snapshots and atomic generation-checked add, replace, reorder, and remove updates whose accepted result is equivalent to rebuilding the same full snapshot.

#### Scenario: Stale semantic update fails closed
r[accessibility_semantics.incremental_updates.scenario]
- GIVEN an incremental update has a stale base generation, duplicate operation, dangling relation, invalid removal, or cyclic replacement
- WHEN it is applied
- THEN the update MUST be rejected without partially changing the accepted tree and MUST return deterministic diagnostics.

### Requirement: Semantic action routing
r[accessibility_semantics.action_routing] The system MUST normalize semantic action requests into typed application intents only after validating the observed generation, node identity, visibility, enablement, exposed action set, value input, and associated application target.

#### Scenario: Assistive action obeys shared enablement
r[accessibility_semantics.action_routing.scenario]
- GIVEN a semantic action targets a current enabled node or a stale, hidden, disabled, unsupported, or malformed node
- WHEN the action is routed
- THEN only the current eligible request MUST produce an application intent, while every rejected request preserves accepted state and returns a deterministic diagnostic.

### Requirement: Semantic renderer adapters
r[accessibility_semantics.adapters] The system SHALL provide checked Meteorite ARIA/live-region and Subwayrat focus/status semantic projections and SHALL keep renderer-measured bounds, platform focus operations, event objects, and native accessibility nodes in renderer-owned adapters.

#### Scenario: Renderer outputs preserve meaning without false equivalence
r[accessibility_semantics.adapters.scenario]
- GIVEN equivalent shared semantic nodes are consumed by Meteorite and Subwayrat
- WHEN each renderer builds its local accessibility output
- THEN stable identities, names, roles, states, relations, actions, and diagnostics MUST agree, while platform-specific fields, unsupported capabilities, and terminal limitations remain explicit.

### Requirement: Semantic fixture evidence
r[accessibility_semantics.fixture_evidence] The system SHOULD publish deterministic semantic fixture and replay evidence separately from visual snapshots and screen-reader or native-platform runtime evidence.

#### Scenario: Semantic evidence cannot masquerade as platform proof
r[accessibility_semantics.fixture_evidence.scenario]
- GIVEN a fixture has a valid semantic snapshot and hash but no browser or native accessibility runtime receipt
- WHEN evidence is classified
- THEN semantic projection MAY be complete while platform runtime evidence MUST remain untested, partial, or unsupported with a reason.

### Requirement: Accessibility source adoption record
r[accessibility_semantics.source_adoption] The system MUST record reviewed WAI-ARIA APG, React Aria/Stately, AccessKit, and Xilem/Masonry revisions or dated snapshots, licenses, adopted concepts, rejected framework coupling, and attribution obligations before implementation is represented as source adoption.

#### Scenario: Unpinned source cannot justify copied behavior
r[accessibility_semantics.source_adoption.scenario]
- GIVEN an implementation claims to copy or adapt source-specific behavior
- WHEN source evidence is reviewed
- THEN immutable source identity, license, copied regions if any, and applicable notices MUST be present or the implementation MUST be described only as an independently developed Rats contract.

### Requirement: Accessibility framework boundary
r[accessibility_semantics.boundary] Ratcore semantic tree construction, validation, updates, and action routing MUST remain pure in-memory logic without Dioxus, DOM, ARIA attribute, AccessKit, Iced, Xilem/Masonry, Ratatui, terminal, window, screen-reader, or platform accessibility dependencies.

#### Scenario: Semantic core runs without a renderer
r[accessibility_semantics.boundary.scenario]
- GIVEN semantic inputs, accepted state, and an action request
- WHEN the pure semantic APIs execute
- THEN all outputs and diagnostics MUST be deterministic without mounting a DOM, opening a terminal or window, or initializing a platform accessibility backend.

### Requirement: Semantic accessibility verification
r[accessibility_semantics.verification] The change MUST publish paired tree, update, action, adapter, fixture, framework-boundary, focused package, dependency-direction, and source-adoption evidence before the expanded semantic-tree contract is accepted.

#### Scenario: Verification keeps platform claims truthful
r[accessibility_semantics.verification.scenario]
- GIVEN semantic projection checks pass while a browser, terminal, native adapter, or screen-reader runtime remains unsupported or untested
- WHEN closeout evidence is reviewed
- THEN the semantic contract MAY be accepted, but missing platform/runtime evidence MUST remain visible and MUST NOT be inferred from pure projection tests.
