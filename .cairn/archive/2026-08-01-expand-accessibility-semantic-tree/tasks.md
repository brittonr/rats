## Phase 1: Source and capability baseline

- [x] [serial] r[accessibility_semantics.source_adoption] Record pinned WAI-ARIA APG, React Aria/Stately, AccessKit, and Xilem/Masonry revisions or dated snapshots, licenses, adopted concepts, rejected framework coupling, and attribution obligations.
- [x] [parallel] r[accessibility_semantics.source_adoption.scenario] Inventory current Ratcore focus output, Meteorite ARIA/live regions, Subwayrat announcements, fixture roles/states, and unsupported platform claims before changing the model.
- [x] [serial] r[accessibility_semantics.vocabulary] Define the bounded Rats role, state, property, relation, action, and renderer-support vocabulary for the pilot fixtures.
- [x] [parallel] r[accessibility_semantics.vocabulary.scenario] Test unknown, malformed, contradictory, and unsupported role/state/action combinations with deterministic diagnostics.

## Phase 2: Pure semantic tree

- [x] [serial] r[accessibility_semantics.tree] Add renderer-neutral semantic node, surface, parent/order, relationship, collection, value, action, and announcement projections using semantic identifiers.
- [x] [parallel] r[accessibility_semantics.tree.scenario] Test menu/dialog and tree snapshots containing focusable and non-focusable nodes, labels/descriptions, selection, expansion, level/position/set-size, values, and available actions.
- [x] [serial] r[accessibility_semantics.validation] Add atomic validation for roots, duplicate IDs, cycles, parents, relations, values, action targets, and focus-to-semantic links.
- [x] [parallel] r[accessibility_semantics.validation.scenario] Prove malformed trees preserve the previous accepted snapshot and return stable ordered issue codes.
- [x] [serial] r[accessibility_semantics.incremental_updates] Add generation-checked full snapshot and incremental add/replace/reorder/remove semantics.
- [x] [parallel] r[accessibility_semantics.incremental_updates.scenario] Test convergence, stale generations, dangling relations, invalid removals, duplicate updates, and atomic rollback.
- [x] [serial] r[accessibility_semantics.action_routing] Route semantic actions into typed application intents only for current, visible, enabled nodes exposing the requested action.
- [x] [parallel] r[accessibility_semantics.action_routing.scenario] Test accepted activation/value changes plus stale, hidden, disabled, unsupported, malformed, and generation-mismatched requests.

## Phase 3: Renderer adapters and evidence

- [x] [serial] r[accessibility_semantics.adapters] Expand Meteorite ARIA/live-region and Subwayrat role/focus/status projections; define the native AccessKit join boundary without adding native types to Ratcore.
- [x] [parallel] r[accessibility_semantics.adapters.scenario] Verify names, descriptions, relationships, collection metadata, states, actions, and unsupported mappings remain visible and renderer-specific bounds stay adapter-owned.
- [x] [serial] r[accessibility_semantics.fixture_evidence] Add deterministic menu/dialog and tree semantic fixtures, replay summaries, diagnostics, and hashes distinct from visual or screen-reader evidence.
- [x] [parallel] r[accessibility_semantics.fixture_evidence.scenario] Reject stale fixture generations, mislabeled platform evidence, missing renderer support reasons, and semantic actions that bypass shared enablement.

## Phase 4: Boundary and verification

- [x] [parallel] r[accessibility_semantics.boundary] Add dependency-direction checks proving Ratcore semantic modules contain no Dioxus, DOM, ARIA attribute, AccessKit, Iced, Xilem/Masonry, Ratatui, terminal, window, or platform accessibility types.
- [x] [parallel] r[accessibility_semantics.boundary.scenario] Build, validate, update, and action-route semantic trees entirely from plain in-memory values.
- [x] [serial] r[accessibility_semantics.verification] Update focus/accessibility, invariant, fixture, renderer-parity, and source-adoption evidence; run focused formatting, Ratcore and affected renderer tests, metadata, hygiene/quality, dependency searches, and Cairn validation/gates without claiming unsupported platform equivalence.

## Drain closeout

The delta now uses the required explicit `## ADDED Requirements` operation. With the checked-in generated Cairn policy, proposal/design/tasks gates, strict validation, semantic sync, and archive pass. Existing quality debt and unsupported platform-runtime evidence remain recorded without weakening the semantic-only acceptance claim.
