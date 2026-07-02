## Phase 1: Dependency boundary

- [x] [serial] r[ratatui_integration.effects_dependency_boundary] Decide whether TachyonFX lives in `rat-showcase` only or in a small Subwayrat-only effects adapter crate/module.
- [x] [parallel] r[ratatui_integration.effects_dependency_boundary.scenario] Record positive evidence that the selected owner can render terminal effects without requiring `ratcore` or Meteorite changes.
- [x] [parallel] r[ratatui_integration.effects_dependency_boundary.validation] Record negative evidence that `ratcore`, Meteorite crates, and default reusable widget crates do not depend on TachyonFX.

## Phase 2: Feature policy and implementation

- [x] [serial] r[ratatui_integration.effects_feature_policy] Add the TachyonFX dependency with explicit features and default features disabled unless a focused follow-up approves a broader feature set.
- [x] [parallel] r[ratatui_integration.effects_feature_policy.scenario] Implement a deterministic terminal effect demo or adapter path that drives effects from explicit elapsed-time inputs.
- [x] [parallel] r[ratatui_integration.effects_feature_policy.validation] Add negative checks for disabled DSL/runtime-string paths, unsupported effects, zero-sized areas, and missing effect support.

## Phase 3: Evidence and validation

- [x] [serial] r[ratatui_integration.effects_dependency_boundary] Update Ratatui integration or renderer parity documentation with the scoped TachyonFX decision and the later parity next action.
- [x] [parallel] r[ratatui_integration.effects_feature_policy.scenario] Run focused `rat-showcase` checks and snapshot/buffer tests after implementation.
- [x] [serial] [depends:cairn-validation] Run Cairn validation/gates when the CLI is available, or record local structure and requirement-ID checks as fallback evidence.
