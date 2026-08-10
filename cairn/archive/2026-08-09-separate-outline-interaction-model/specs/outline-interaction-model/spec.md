# Outline Interaction Model Specification Delta

## Purpose

Defines a local outline update model and separates semantic state from parser capability, renderer state, and application authority.

## ADDED Requirements

### Requirement: Outline interaction ownership inventory

r[outline_interaction.inventory] The system MUST inventory document content, editor state, parser strategy, heading index, folds, TODO state, cursor, viewport, scrolling, rendering, history, and application authority before extraction.

#### Scenario: Render-time mutation remains visible

r[outline_interaction.inventory.scenario]
- GIVEN `OutlineState`, actions, and rendering can rebuild indexes or change scroll
- WHEN the inventory classifies fields and branches
- THEN each mutation MUST have one canonical owner, migration action, compatibility impact, and evidence plan.

### Requirement: Explicit outline interaction policy

r[outline_interaction.policy] The system MUST document content revision, index consistency, heading identity, folds, TODO cycling, subtree edits, parser replacement, viewport, repair, invalidation, and compatibility policy.

#### Scenario: Existing behavior is not selected implicitly

r[outline_interaction.policy.scenario]
- GIVEN action and rendering paths can repair state at different times
- WHEN policy selects the update boundary
- THEN tests and evidence MUST name each API, parser, no-op, scroll-timing, identity, or user-visible change.

### Requirement: Consistent outline model

r[outline_interaction.model] The local model MUST bind one content revision to editor content, cursor, accepted heading index, fold facts, TODO policy, parser identity facts, and bounded interaction state.

#### Scenario: Accepted state is never dirty

r[outline_interaction.model.scenario]
- GIVEN content or parser facts change, parsing fails, a level is invalid, or a message is stale
- WHEN update validates the candidate
- THEN it MUST commit matching content and index atomically or preserve the complete previous model with deterministic diagnostics.

### Requirement: Pure outline reducer

r[outline_interaction.reducer] The reducer MUST process typed text edit, cursor, fold, TODO, promotion, demotion, subtree, parser, content replacement, and viewport messages through accepted, ignored, or rejected transitions.

#### Scenario: Structural edit is atomic

r[outline_interaction.reducer.scenario]
- GIVEN promotion, demotion, insertion, deletion, or subtree movement creates an invalid candidate
- WHEN update computes content and heading facts
- THEN it MUST preserve content, revision, cursor, headings, and folds without partial mutation.

### Requirement: Immutable outline projection

r[outline_interaction.projection] A pure projection MUST derive visible lines, heading facts, folds, cursor facts, eligible actions, scroll requests, diagnostics, and invalidation from accepted model and supplied viewport facts.

#### Scenario: Projection does not repair state

r[outline_interaction.projection.scenario]
- GIVEN an accepted outline model and bounded viewport facts
- WHEN projection executes repeatedly
- THEN it MUST return deterministic output and MUST NOT change content, revision, index, cursor, folds, TODO state, or parser facts.

### Requirement: Safe outline parser boundary

r[outline_interaction.parser_boundary] Built-in parser selection MUST use explicit strategy values, and custom parsing MUST remain a caller-supplied capability without unsafe pointers or stored callback authority in the model.

#### Scenario: Custom parser failure fails closed

r[outline_interaction.parser_boundary.scenario]
- GIVEN a custom parser fails, returns malformed facts, exceeds bounds, or has a stale identity revision
- WHEN update processes its result
- THEN it MUST preserve accepted model state, return diagnostics, and MUST NOT dereference a raw pointer or publish a partial index.

### Requirement: Separate outline renderer state

r[outline_interaction.renderer_state] Terminal geometry, visible-row count, scroll offset, gutter width, style, text measurement, and hit maps MUST remain separate from semantic outline state.

#### Scenario: Rendering cannot mutate outline meaning

r[outline_interaction.renderer_state.scenario]
- GIVEN accepted outline state enters rendering
- WHEN render, resize, or hit-map projection executes
- THEN it MUST NOT change content, revision, cursor, headings, folds, TODO state, parser facts, or application data.

### Requirement: Outline compatibility boundary

r[outline_interaction.compatibility] The migration MUST provide a documented path from `OutlineState`, `handle_action`, and `StatefulWidget` use to separate model, update, projection, renderer, and intent owners.

#### Scenario: Compatibility does not preserve render repair

r[outline_interaction.compatibility.scenario]
- GIVEN an existing caller uses mutable stateful rendering
- WHEN it migrates through the compatibility adapter
- THEN accepted semantic behavior MUST use update, and rendering MUST NOT retain index rebuild or semantic scroll authority.

### Requirement: Bounded outline promotion

r[outline_interaction.promotion] The model MUST remain in `rat-outline` and MUST NOT introduce a Ratcore document, view, text-position, decoration, or history API without the accepted consumer gate and a separate Cairn.

#### Scenario: Local reducer is not a shared editor contract

r[outline_interaction.promotion.scenario]
- GIVEN local update and replay evidence passes
- WHEN shared status is evaluated
- THEN the system MUST record local completion only and MUST NOT claim Meteorite editor parity or downstream document authority.

### Requirement: Outline framework and authority boundary

r[outline_interaction.boundary] The pure model MUST have no Ratatui, physical geometry, callback storage, filesystem, watcher, executor, persistence, or downstream application authority dependency.

#### Scenario: Outline intent cannot mutate an external document

r[outline_interaction.boundary.scenario]
- GIVEN update returns an application intent
- WHEN the caller receives it
- THEN current document identity, revision, capability, and authorization MUST be attached before an effect, and the model MUST NOT save or execute it.

### Requirement: Outline interaction verification

r[outline_interaction.verification] The extraction MUST publish inventory, policy, model, reducer, projection, parser, renderer, compatibility, promotion, unsafe, lint, and dependency evidence.

#### Scenario: Action tests do not prove render purity

r[outline_interaction.verification.scenario]
- GIVEN all outline actions pass reducer tests
- WHEN completion is evaluated
- THEN the change MUST remain incomplete if rendering can rebuild semantic state or the parser boundary still requires unsafe pointer access.
