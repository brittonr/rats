## Phase 1: Policy definition

- [x] [serial] r[ratatui_integration.feature_policy] Define the Ratatui feature policy for reusable crates, app shells, backend adapters, web/Ratzilla consumers, optional data features, and unstable APIs.
- [x] [parallel] r[ratatui_integration.feature_policy.scenario] Add positive policy rows for approved backend opt-in, backend-free reusable crates, approved serde/palette/calendar/layout-cache use, and documented unstable experiments.
- [x] [parallel] r[ratatui_integration.feature_policy.validation] Add negative policy cases for accidental backend feature leakage, unapproved unstable features, missing feature owner, missing reason, and web-incompatible feature combinations.

## Phase 2: Enforcement and docs

- [x] [serial] r[ratatui_integration.feature_policy] Add docs and optional hygiene/cargo-metadata checks that enforce or report Ratatui feature policy decisions.
- [x] [parallel] r[ratatui_integration.feature_policy.scenario] Verify approved app shells and backend adapters still compile with their explicit feature sets.
- [x] [parallel] r[ratatui_integration.feature_policy.validation] Verify reusable crates and Ratzilla-consumed crates fail closed or report diagnostics when backend or unstable features appear unexpectedly.

## Phase 3: Validation

- [x] [serial] [depends:verification] Run cargo metadata/tree checks, focused affected package checks, Ratzilla wasm checks where relevant, docs updates, local Cairn structure checks, and Cairn validation/gates when the CLI is available.
