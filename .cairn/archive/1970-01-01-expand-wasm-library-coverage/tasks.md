## Phase 1: Baseline and identity ownership

- [x] [serial] r[wasm_library_coverage.inventory] Generate the exact reusable Subwayrat and Meteorite component package/feature inventories and record the current 26-of-27 Subwayrat result plus any Meteorite warnings or blockers.
- [x] [parallel] r[wasm_library_coverage.inventory.scenario] Add malformed inventory tests for omitted, duplicate, reordered, native-scoped, role-incompatible, and stale package/feature rows.
- [x] [serial] r[wasm_library_coverage.identity_generation] Migrate `rat-layers` creation APIs from ambient UUID v4 generation to caller-supplied typed IDs without retaining generators or callbacks.
- [x] [parallel] r[wasm_library_coverage.identity_generation.scenario] Test fixed supplied IDs, duplicate IDs, malformed IDs, stale creation generations, serialization compatibility, and atomic no-change rejection.
- [x] [serial] r[wasm_library_coverage.identity_generation] Audit and migrate equivalent ambient identity generation in the admitted Meteorite component profile, including docking node creation, or classify a non-passing blocker with a dependent change.

## Phase 2: Maintained compile profiles

- [x] [serial] r[wasm_library_coverage.subwayrat_profile] Add the exact `wasm32-unknown-unknown` compile requirement for the generated reusable Subwayrat package profile.
- [x] [parallel] r[wasm_library_coverage.subwayrat_profile.scenario] Prove the complete generated profile compiles and a seeded `uuid/v4`-without-owner or Crossterm dependency fails the profile.
- [x] [serial] r[wasm_library_coverage.meteorite_profile] Add a distinct generated Meteorite component-library WASM compile profile with explicit web/default feature policy.
- [x] [parallel] r[wasm_library_coverage.meteorite_profile.scenario] Prove every generated member compiles and that application shells/evidence harnesses cannot silently enter the library profile.

## Phase 3: Evidence and closeout

- [x] [parallel] r[wasm_library_coverage.boundary] Add dependency/source checks keeping browser globals, RNG handles, Ratzilla, Dioxus runtime handles, Crossterm, and native terminal effects out of Ratcore and reusable identity state.
- [x] [serial] r[wasm_library_coverage.verification] Add workspace/CI commands, exact receipts, profile freshness generation, documentation, native regression checks, and maintained aggregate integration.
- [x] [parallel] r[wasm_library_coverage.verification.scenario] Prove stale package sets, changed features, skipped packages, compile-only relabeling, and browser-runtime overclaims remain non-passing; run Cairn proposal/design/tasks gates and strict validation.

## Closeout

Generated profiles now contain all 27 reusable Subwayrat packages and 13 reusable Meteorite component/umbrella packages. Caller-owned layer and docking creation removed default UUID v4/Web Crypto acquisition. The focused profile passed native identity regressions, eight malformed/profile matrix tests, both locked exact `wasm32-unknown-unknown` package sweeps, metadata, hygiene, package formatting, and proposal/design gates. Evidence remains compile-only; mounted browser, host-effect, release, and downstream claims are unchanged.
