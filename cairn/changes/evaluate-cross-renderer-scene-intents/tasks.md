## Phase 1: Sources and current-surface inventory

- [ ] [serial] r[scene_intent_evaluation.source_adoption] Record pinned Vello, Skia/Piet, and egui revisions or documentation snapshots, licenses, evaluated concepts, rejected coupling, and attribution obligations.
- [ ] [parallel] r[scene_intent_evaluation.source_adoption.scenario] Verify immutable provenance and notices for any copied evaluation material or record fixtures and validators as independently authored Rats artifacts.
- [ ] [serial] r[scene_intent_evaluation.inventory] Inventory rat-canvas, nodegraph, image, chart, animation, chrome, hit-map, Ratzilla, Meteorite, and Iced-pilot drawing paths and classify domain, scene-candidate, layout/measurement, paint/resource, and divergent ownership.
- [ ] [parallel] r[scene_intent_evaluation.inventory.scenario] Reject duplicate/missing ownership rows, unsupported claims without reasons, duplication claims without two concrete paths, and incomplete rows without next actions.
- [ ] [parallel] r[scene_intent_evaluation.dependency_baseline] Capture current inverse dependency trees and prove no Vello, Skia, Piet, egui, wgpu, font, image, or new graphics dependency is introduced by evaluation.

## Phase 2: Candidate contract fixtures

- [ ] [serial] r[scene_intent_evaluation.candidate] Document and encode plain evaluation fixtures for bounded identity, generation, groups, transforms, rectangular clips, z/layers, basic shapes, semantic fill/stroke roles, and optional hit metadata.
- [ ] [parallel] r[scene_intent_evaluation.candidate.scenario] Test deterministic canonical encoding/hash and invalid duplicate IDs, non-finite/overflow geometry, invalid clips/order, unknown theme roles, stale hit/semantic references, and excessive limits.
- [ ] [serial] r[scene_intent_evaluation.exclusions] Evaluate text, images, paths, gradients, blend/filter/shadow/opacity, animation, units/precision, resources, accessibility, and damage/invalidation and record each as bounded candidate, renderer-owned, deferred, or rejected.
- [ ] [parallel] r[scene_intent_evaluation.exclusions.scenario] Ensure omitted operations fail visibly and candidate fixtures cannot smuggle renderer handles, text shaping, images, callbacks, or arbitrary paint properties.
- [ ] [serial] r[scene_intent_evaluation.hit_map_feasibility] Test whether candidate accepted transforms/clips/z-order can derive existing pointer hit-region inputs without creating a second router.
- [ ] [parallel] r[scene_intent_evaluation.hit_map_feasibility.scenario] Cover overlapping, clipped, hidden, disabled, decorative, pass-through, stale, and transformed candidate items with deterministic route-input diagnostics.

## Phase 3: Feasibility and promotion decision

- [ ] [serial] r[scene_intent_evaluation.renderer_matrix] Publish operation-by-operation Ratatui cell, Meteorite SVG/canvas, and Iced/native feasibility with support status, unit/precision mapping, approximation, divergence, evidence role, dependency cost, and next action.
- [ ] [parallel] r[scene_intent_evaluation.renderer_matrix.scenario] Reject exact support based on terminal glyph approximation, semantic bytes presented as render proof, experimental-only second consumers, and missing unsupported reasons.
- [ ] [serial] r[scene_intent_evaluation.consumer_gate] Identify whether two maintained consumers need the same bounded intent and measure expected duplication removal, adapter complexity, accessibility/input fit, compile/dependency cost, and ownership.
- [ ] [parallel] r[scene_intent_evaluation.consumer_gate.scenario] Prove an experimental Iced target alone cannot satisfy the second-maintained-consumer gate and hypothetical future use cannot count as current evidence.
- [ ] [serial] r[scene_intent_evaluation.decision] Record promote, defer, or reject; promotion MUST open a separate bounded pilot Cairn before public API or renderer implementation.
- [ ] [parallel] r[scene_intent_evaluation.decision.scenario] Verify promote names consumers/operations/evidence/owner, defer names triggers, and reject preserves renderer-owned drawing rationale.

## Phase 4: Verification

- [ ] [parallel] r[scene_intent_evaluation.boundary] Prove evaluation fixtures and validators contain no renderer, GPU, window, font, image, text-shaping, DOM, terminal buffer, resource handle, callback, clock, or executor ownership.
- [ ] [parallel] r[scene_intent_evaluation.boundary.scenario] Build and hash candidate intent entirely from plain values without rendering and classify that evidence only as semantic evaluation.
- [ ] [serial] r[scene_intent_evaluation.verification] Update renderer-parity/shared-core inventory, canvas/nodegraph notes, pointer/semantic boundary evidence, source audit, and decision record; run focused Ratcore validator tests if added, metadata, hygiene/quality, dependency searches, and Cairn validation/gates.
