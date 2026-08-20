## Phase 1: Plan model and validation

- [x] [serial] [depends:build-clockless-animation-player-core] r[animation_composition.plan_model] Define plan, node, clip-reference, root, limit, and validation contracts with stable IDs.
- [x] [parallel] r[animation_composition.failure_boundary] Add negative plan tests for empty groups, duplicate IDs, missing references, cycles, conflicts, overflow, and capacity limits.

## Phase 2: Deterministic evaluation

- [x] [serial] r[animation_composition.evaluation] Implement sequence, parallel, and stagger schedule derivation from one explicit logical timeline.
- [x] [parallel] r[animation_composition.evaluation.scenario] Add nested boundary tests and compare one large tick with equivalent smaller ticks.
- [x] [parallel] r[animation_composition.ordering] Prove stable sample and lifecycle-event order across nested plans and equal logical times.

## Phase 3: Group lifecycle and accessibility

- [x] [serial] r[animation_composition.lifecycle] Implement group start, pause, resume, cancel, and completion propagation without renderer state.
- [x] [parallel] r[animation_composition.lifecycle.scenario] Add group lifecycle tests for inactive, active, completed, and cancelled descendants.
- [x] [parallel] r[animation_composition.reduced_motion] Apply explicit motion preference before effective plan schedule evaluation.
- [x] [parallel] r[animation_composition.bounds] Add summarized crossing or capacity behavior for ticks that cross more events than the output limit.

## Phase 4: Verification

- [x] [serial] r[animation_composition.verification] Add examples and documentation, then run focused Ratcore, formatting, invariant, and Cairn checks.
