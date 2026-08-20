## Phase 1: Shared animation core

- [x] [serial] r[animation_parity.shared_timeline] Define the renderer-neutral `ratcore` animation model with stable IDs, timing, easing, playback, target scope, and reduced-motion fields.
- [x] [parallel] r[animation_parity.shared_timeline.scenario] Add positive reducer tests that advance animation state from explicit elapsed-time inputs and produce deterministic progress checkpoints.
- [x] [parallel] r[animation_parity.failure_boundary] Add negative reducer tests for invalid timing, unknown easing, missing targets, duplicate IDs, and unsupported playback policies.

## Phase 2: Renderer adapter contracts

- [x] [serial] r[animation_parity.renderer_adapters] Define adapter contracts for Subwayrat/TachyonFX projection and Meteorite/Dioxus/CSS projection without adding renderer dependencies to `ratcore`.
- [x] [parallel] r[animation_parity.renderer_adapters.scenario] Implement or prototype Subwayrat projection for supported semantic effect families, using TachyonFX only behind the renderer adapter boundary.
- [x] [parallel] r[animation_parity.renderer_adapters.scenario] Implement or prototype Meteorite projection using Dioxus state plus CSS classes or variables for the same shared animation IDs.
- [x] [parallel] r[animation_parity.failure_boundary.scenario] Add adapter negative tests for unsupported effect families, zero-sized terminal regions, empty DOM scopes, disabled animation preference, and missing adapter support.

## Phase 3: Parity evidence

- [x] [serial] r[renderer_parity_matrix.animation_rows] Add animation/effects rows to the renderer parity matrix with shared-core owner, Subwayrat status, Meteorite status, divergence reason, evidence, and next action.
- [x] [parallel] r[animation_parity.parity_evidence] Add replay or snapshot fixtures that record shared logical animation state and renderer artifacts with BLAKE3 hashes.
- [x] [parallel] r[animation_parity.reduced_motion] Prove reduced-motion behavior produces deterministic snap/no-op semantics in both renderer projections.

## Phase 4: Validation

- [x] [serial] r[animation_parity.parity_evidence.scenario] Run focused `ratcore`, `rat-showcase`, `met-showcase`, and `subwayrat-web` checks for the implemented slice.
- [x] [parallel] r[renderer_parity_matrix.animation_rows.validation] Run renderer parity matrix validation with positive complete/partial rows and negative missing-evidence/missing-reason rows.
- [x] [serial] [depends:cairn-validation] Run Cairn validation/gates when the CLI is available, or record local structure and requirement-ID checks as fallback evidence.
