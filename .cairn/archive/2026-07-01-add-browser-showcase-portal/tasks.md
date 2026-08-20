## Phase 1: Shared browser showcase catalog

- [x] [serial] r[showcase_fixtures.browser_showcase_catalog] Add pure Ratcore catalog types and builders for browser showcase entries covering Meteorite web, Subwayrat Ratzilla web, fixture IDs, launch/build commands, validation profile labels, evidence docs, and unsupported reasons.
- [x] [parallel] r[showcase_fixtures.browser_showcase_catalog.scenario] Add positive tests proving the built-in catalog lists both web showcase entries, stable renderer labels, supported fixture IDs, and evidence links.
- [x] [parallel] r[showcase_fixtures.browser_showcase_catalog.validation] Add negative tests for duplicate entry IDs, missing renderer labels, missing launch/build commands, complete evidence without validation links, and unsupported rows without reasons.

## Phase 2: Browser landing and Ratzilla navigation

- [x] [serial] r[showcase_fixtures.browser_showcase_surface] Add a repo-owned browser showcase landing surface backed by the shared catalog, with links or launch instructions for `met-showcase` and `rat-ratzilla`.
- [x] [parallel] r[showcase_fixtures.browser_showcase_surface.scenario] Verify the landing surface displays each catalog entry, renderer label, package path, supported fixture IDs, validation profile, and evidence status.
- [x] [parallel] r[showcase_fixtures.browser_showcase_surface.validation] Verify missing browser tooling, unsupported native-only behavior, incomplete smoke evidence, and unsupported renderer fixtures remain visible with deterministic diagnostics.
- [x] [serial] r[subwayrat_web_renderer.shared_fixture_navigation] Expand the Ratzilla web showcase shell to derive selected shared fixture labels and evidence from shared fixture/catalog data while keeping browser setup isolated from reusable widget crates.
- [x] [parallel] r[subwayrat_web_renderer.shared_fixture_navigation.scenario] Verify the Ratzilla browser shell displays stable fixture IDs, labels, renderer support status, evidence text, and launch/help context from shared catalog data.
- [x] [parallel] r[subwayrat_web_renderer.shared_fixture_navigation.validation] Verify unknown fixture IDs, unsupported renderer rows, and missing catalog evidence produce deterministic diagnostics instead of panics or hidden omissions.

## Phase 3: Validation and evidence

- [x] [serial] r[subwayrat_web_renderer.browser_portal_evidence] Extend focused validation or docs evidence so browser showcase status distinguishes Meteorite web, Subwayrat Ratzilla web, bundle/smoke status, and unsupported native-only paths.
- [x] [parallel] r[subwayrat_web_renderer.browser_portal_evidence.scenario] Run focused catalog tests, Ratzilla native smoke tests, web bundle/smoke checks where available, and docs/README checks for the browser showcase commands.
- [x] [parallel] r[subwayrat_web_renderer.browser_portal_evidence.validation] Verify missing Trunk, Chromium, or browser-smoke prerequisites fail closed with deterministic setup diagnostics.
- [x] [serial] [depends:verification] Run Cairn validation/gates for `add-browser-showcase-portal` and record any environment blockers in the evidence docs.
