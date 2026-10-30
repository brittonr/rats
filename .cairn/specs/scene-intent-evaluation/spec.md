# Scene Intent Evaluation Specification

## Purpose

Defines a fail-closed evaluation and promotion gate for any future renderer-neutral graphics scene intent.

## Requirements

### Requirement: Graphics source adoption record
r[scene_intent_evaluation.source_adoption] The system MUST record reviewed Vello, Skia/Piet, and egui revisions or documentation snapshots, licenses, evaluated scene/interaction concepts, rejected framework/backend coupling, and attribution obligations.

#### Scenario: Evaluation claims have provenance
r[scene_intent_evaluation.source_adoption.scenario]
- GIVEN an evaluated operation or algorithm is described as copied or adapted from an external graphics/UI source
- WHEN provenance is reviewed
- THEN immutable source identity, applicable license, copied regions if any, notices, and rejected backend assumptions MUST be recorded.

### Requirement: Cross-renderer drawing inventory
r[scene_intent_evaluation.inventory] The system MUST inventory current canvas, nodegraph, image, chart, animation, chrome, and hit-map paths and classify each datum or operation as domain-owned, candidate pure scene intent, renderer-owned layout/measurement, renderer-owned paint/resource execution, or intentionally divergent.

#### Scenario: Candidate scene does not duplicate domain state
r[scene_intent_evaluation.inventory.scenario]
- GIVEN node position, selection, action enablement, animation timeline, text measurement, or graphics resource lifetime already has an owner
- WHEN the inventory is validated
- THEN a candidate scene MUST be classified only as an immutable projection and MUST NOT become a second mutable source of truth.

### Requirement: Graphics dependency baseline
r[scene_intent_evaluation.dependency_baseline] The evaluation MUST capture current graphics/UI inverse dependency trees and MUST NOT add Vello, Skia, Piet, egui, wgpu, font, image, windowing, or renderer dependencies.

#### Scenario: Evaluation remains dependency-free
r[scene_intent_evaluation.dependency_baseline.scenario]
- GIVEN candidate scene concepts and feasibility fixtures are added
- WHEN workspace metadata and inverse dependency trees are compared
- THEN no new graphics/UI backend dependency MAY be reachable and any accidental dependency MUST fail the evaluation boundary.

### Requirement: Bounded candidate scene fixtures
r[scene_intent_evaluation.candidate] The evaluation SHALL define only plain non-public candidate fixtures for stable scene/item identity, generation, ordered groups/items, affine transforms, rectangular clips, z/layer order, bounded basic shape intent, semantic fill/stroke roles, and optional pointer hit metadata using validated units and limits.

#### Scenario: Invalid candidate encoding fails deterministically
r[scene_intent_evaluation.candidate.scenario]
- GIVEN a candidate fixture has duplicate IDs, stale generation, non-finite or overflowing transforms/geometry, invalid clips/order, unknown theme roles, dangling hit/semantic references, or excessive limits
- WHEN evaluation validation runs
- THEN canonical output MUST be rejected with deterministic diagnostics and no renderer operation MUST execute.

### Requirement: Explicit graphics exclusions
r[scene_intent_evaluation.exclusions] The evaluation MUST classify text shaping/fonts, images/codecs, arbitrary paths, gradients, opacity, blend modes, filters, shadows, animation, coordinate precision, resources, accessibility, and damage/invalidation as bounded candidate, renderer-owned, deferred, or rejected with evidence and next action.

#### Scenario: Unsupported operation cannot enter an open property bag
r[scene_intent_evaluation.exclusions.scenario]
- GIVEN an excluded operation or renderer handle is requested
- WHEN candidate validation runs
- THEN it MUST fail explicitly and MUST NOT be represented through arbitrary strings, untyped properties, callbacks, or opaque resource handles.

### Requirement: Shared-geometry hit-map feasibility
r[scene_intent_evaluation.hit_map_feasibility] The evaluation SHOULD determine whether accepted candidate transforms, clips, visibility, z-order, hit identity, and interaction sense can project inputs for the existing pointer router without defining a second event, capture, or route policy.

#### Scenario: Visual and hit geometry use one candidate transform
r[scene_intent_evaluation.hit_map_feasibility.scenario]
- GIVEN a transformed or clipped candidate item exposes a hit target
- WHEN hit-map feasibility is evaluated
- THEN the derived region MUST use the same accepted geometry and ordering, while pointer event normalization, capture, pass-through, and application routing remain owned by the existing pointer contract.

### Requirement: Renderer feasibility matrix
r[scene_intent_evaluation.renderer_matrix] The system MUST publish operation-level feasibility for Ratatui cells, Meteorite SVG/canvas, and Iced/native graphics including status, unit/precision mapping, approximation/divergence, evidence role, dependency cost, unsupported reason, and next action.

#### Scenario: Approximation is not exact support
r[scene_intent_evaluation.renderer_matrix.scenario]
- GIVEN a terminal approximates a shape with cells/glyphs or a candidate fixture has a deterministic hash without live rendering
- WHEN support is classified
- THEN approximation and semantic evidence MUST remain distinct from exact operation support and renderer runtime evidence.

### Requirement: Two-maintained-consumer gate

r[scene_intent_evaluation.consumer_gate] A scene-intent implementation MAY be promoted only when at least two maintained renderer targets demonstrate a concrete need for the same bounded operations and evidence shows expected semantic-geometry reuse outweighs adapter, dependency, accessibility, precision, and maintenance cost.

#### Scenario: One consumer is insufficient alone

r[scene_intent_evaluation.consumer_gate.scenario]
- GIVEN one maintained renderer can consume a candidate scene and Iced, also maintained, has no scene adapter or demonstrated need
- WHEN promotion is evaluated
- THEN the gate MUST remain unsatisfied unless another maintained renderer has concrete evidenced need, Iced counts only when it demonstrates its own concrete need for the same bounded operations, and hypothetical future consumers MUST NOT count.

### Requirement: Scene evaluation decision
r[scene_intent_evaluation.decision] Closeout MUST record promote, defer, or reject; promotion MUST name bounded consumers, operations, ownership, dependencies, accessibility/input strategy, and evidence plan and MUST open a separate pilot Cairn before implementation or public API.

#### Scenario: Evaluation cannot become implementation implicitly
r[scene_intent_evaluation.decision.scenario]
- GIVEN candidate fixtures validate successfully
- WHEN the evaluation closes
- THEN no production renderer adapter, graphics dependency, or public scene API MAY be added unless the promote decision satisfies the gate and a separate pilot change is accepted.

### Requirement: Scene evaluation boundary
r[scene_intent_evaluation.boundary] Candidate fixtures, validators, matrices, and decisions MUST remain deterministic without renderer, GPU, window, font, image, text-shaping, DOM, terminal buffer, resource handle, callback, clock, or executor dependencies.

#### Scenario: Intent hash is not render proof
r[scene_intent_evaluation.boundary.scenario]
- GIVEN a candidate scene fixture can be canonically encoded and hashed from plain values
- WHEN evidence is recorded
- THEN it MUST be labeled semantic evaluation evidence and MUST NOT satisfy terminal, browser, native, pixel, or GPU runtime evidence.

### Requirement: Scene evaluation verification
r[scene_intent_evaluation.verification] The evaluation MUST have source, inventory, dependency, candidate/exclusion, hit-map, renderer-matrix, consumer-gate, decision, deterministic-fixture, and boundary evidence before closeout.

#### Scenario: Verification cannot imply a renderer pilot
r[scene_intent_evaluation.verification.scenario]
- GIVEN all evaluation fixtures, matrices, and hashes pass
- WHEN closeout evidence is reviewed
- THEN the result MUST still be only promote, defer, or reject, and no production API, renderer adapter, or runtime support MAY be claimed without a separate accepted pilot Cairn.
