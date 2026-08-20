# Headless Component Contracts Specification Delta

## Purpose

Defines one production tree interaction model for Ratcore, Subwayrat, Meteorite, and interaction replay.

## ADDED Requirements

### Requirement: Tree interaction inventory

r[tree_interaction.inventory] The system MUST inventory every production and replay owner of tree identity, expansion, active state, selection, cancellation, navigation, repair, scroll state, focus, projection, and semantics before migration.

#### Scenario: Duplicate behavior remains visible

r[tree_interaction.inventory.scenario]
- GIVEN Subwayrat, Meteorite, and replay implement tree behavior
- WHEN the inventory classifies each state and transition
- THEN it MUST identify the authoritative owner, adapter state, duplicated decisions, compatibility surface, and migration action for each item.

### Requirement: Stable tree interaction model

r[tree_interaction.model] The shared tree model MUST use validated stable node identities, an atomic catalog generation, parent and order facts, expanded identities, active identity, disabled state, and explicit navigation policy without position-based durable identity.

#### Scenario: Invalid catalog preserves accepted state

r[tree_interaction.model.scenario]
- GIVEN a replacement has duplicate identities, missing parents, a cycle, invalid order, excessive structure, or a stale generation
- WHEN the model validates the replacement
- THEN it MUST reject the replacement, preserve the last accepted model, and return deterministic diagnostics without partial repair.

### Requirement: Pure tree reducer

r[tree_interaction.reducer] The tree reducer MUST process renderer-neutral navigation, expand, collapse, toggle, focus, activation, cancellation, and replacement messages through deterministic accepted or preserved transitions with typed intents, diagnostics, and invalidation.

#### Scenario: Collapse and replacement repair by identity

r[tree_interaction.reducer.scenario]
- GIVEN the active node becomes hidden, disabled, removed, or stale
- WHEN collapse or catalog replacement occurs
- THEN policy MUST preserve a valid identity or select the documented ancestor or eligible fallback without selecting an unrelated positional row.

### Requirement: Tree interaction policy

r[tree_interaction.policy] The system MUST document shared policy for traversal, disabled nodes, expansion, collapse, activation, cancellation, catalog replacement, active repair, and empty trees before adapters migrate.

#### Scenario: Compatibility changes are explicit

r[tree_interaction.policy.scenario]
- GIVEN current renderer and replay behavior differs
- WHEN shared policy selects one behavior
- THEN tests and evidence MUST name the selected policy and each intentional API, user-visible, semantic, or fixture change.

### Requirement: Tree projection and semantics

r[tree_interaction.projection] The shared tree projection MUST derive ordered visible rows, stable identity, level, position, set size, expanded state, active state, disabled state, eligible actions, focus facts, and semantic-tree records from accepted model state.

#### Scenario: Adapters do not recompute tree meaning

r[tree_interaction.projection.scenario]
- GIVEN an accepted tree model
- WHEN visual and accessibility adapters build output
- THEN both MUST consume the same visible order, active identity, expanded state, actions, and collection metadata without another traversal or repair policy.

### Requirement: Tree renderer adapters

r[tree_interaction.adapters] Subwayrat and Meteorite tree adapters MUST normalize physical input into shared messages and translate projections and intents into renderer-owned scrolling, focus, drawing, markup, and callbacks.

#### Scenario: Renderers share semantic transitions

r[tree_interaction.adapters.scenario]
- GIVEN equivalent accepted state and semantic input
- WHEN both adapters process the input
- THEN accepted state, typed intents, semantic projection, and diagnostics MUST agree while geometry, focus APIs, event objects, and presentation remain local.

### Requirement: Tree replay convergence

r[tree_interaction.replay] `TreeReplayTarget` MUST delegate navigation, expansion, collapse, activation, cancellation, and repair to the production tree reducer.

#### Scenario: Replay proves production behavior

r[tree_interaction.replay.scenario]
- GIVEN equivalent initial catalog, policy, and logical messages
- WHEN replay and production adapters complete the sequence
- THEN model state, intents, projections, and diagnostics MUST agree while replay bounds and assertion formatting remain replay-owned.

### Requirement: Tree authority and framework boundary

r[tree_interaction.boundary] Shared tree logic MUST remain pure in-memory behavior without renderer types, physical geometry, callbacks, executors, clocks, I/O, or authority to execute application or downstream commands.

#### Scenario: Selection remains a proposal

r[tree_interaction.boundary.scenario]
- GIVEN a user activates an eligible tree node
- WHEN the reducer accepts activation
- THEN it MUST return a typed selection proposal and MUST NOT execute a callback, read application state, or authorize an external effect.

### Requirement: Tree interaction verification

r[tree_interaction.verification] The migration MUST publish inventory, policy, model, reducer, projection, semantics, adapter, replay, boundary, focused package, lint, and dependency-direction evidence.

#### Scenario: Visual evidence cannot close behavior gaps

r[tree_interaction.verification.scenario]
- GIVEN tree output looks similar across renderers
- WHEN reducer, negative-state, semantic, or replay convergence evidence is absent
- THEN the tree family MUST remain incomplete and visual output MUST NOT substitute for missing behavior evidence.
