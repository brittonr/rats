## Phase 1: Registry and state contract

- [x] [serial] r[subwayrat_web_renderer.functional_fixture_registry] Define the private Ratzilla fixture implementation registry and validate it against shared browser catalog membership and support status.
- [x] [parallel] r[subwayrat_web_renderer.functional_fixture_registry.scenario] Reject duplicate, unknown, missing-implementation, native-only, unsupported-complete, and evidence-free entries without hiding catalog rows.
- [x] [serial] r[subwayrat_web_renderer.functional_fixture_state] Add typed showcase navigation/fixture messages, accepted state transitions, invalidation, and deterministic diagnostics.
- [x] [parallel] r[subwayrat_web_renderer.functional_fixture_state.scenario] Test valid selection/activation/cancel plus disabled, stale, malformed, unsupported, and out-of-bounds no-change outcomes.

## Phase 2: Real fixture rendering

- [x] [serial] r[subwayrat_web_renderer.functional_fixture_rendering] Implement actual `dialog.basic`, `chrome.shell`, and `theme.tokens` Ratatui render adapters from accepted shared/local state while retaining catalog context separately.
- [x] [parallel] r[subwayrat_web_renderer.functional_fixture_rendering.scenario] Add normal, empty/tiny, malformed, disabled, and clipped `TestBackend` evidence unique to each real fixture implementation.
- [x] [serial] r[subwayrat_web_renderer.functional_fixture_rendering] Evaluate `knowledge.workflow` and additional widgets through the same dependency/interaction gate; add only passing rows and keep rejected candidates visible with reasons.

## Phase 3: Mounted evidence

- [x] [serial] r[subwayrat_web_renderer.functional_fixture_evidence] Extend the browser harness to select, render, and interact with every maintained Ratzilla fixture and observe post-reducer state.
- [x] [parallel] r[subwayrat_web_renderer.functional_fixture_evidence.scenario] Prove label-only/catalog-only output, stale fixture state, missing redraw, and event-delivery-only artifacts cannot satisfy functional fixture evidence.
- [x] [parallel] r[subwayrat_web_renderer.functional_fixture_boundary] Verify Ratcore and reusable widgets gain no Ratzilla/browser lifecycle dependency or retained renderer callback.
- [x] [serial] r[subwayrat_web_renderer.functional_fixture_verification] Update catalog/parity/docs, run exact WASM type/link/bundle/browser checks, native tests/showcase regressions, quality reporting, and Cairn gates plus strict validation.
