## Phase 1: Geometry and capability policy

- [x] [serial] r[subwayrat_web_renderer.measured_browser_geometry] Define bounded host/grid/cell measurements with explicit generation and remove fixed runtime `80×24` authorization.
- [x] [parallel] r[subwayrat_web_renderer.measured_browser_geometry.scenario] Test accepted resize plus zero, detached, non-finite, overflowing, stale-generation, and out-of-bounds geometry without state mutation.
- [x] [serial] r[subwayrat_web_renderer.browser_input_capabilities] Inventory exact Ratzilla/backend/browser exposure for wheel, drag/capture, Meta, touch, focus, composition/text, repeat, and location.
- [x] [parallel] r[subwayrat_web_renderer.browser_input_capabilities.scenario] Reject complete status without direct mounted evidence and keep simulated/fallback-only capabilities partial.

## Phase 2: Shell adapters and lifecycle

- [x] [serial] r[subwayrat_web_renderer.extended_browser_input] Implement single-owner normalization for admitted Ratzilla and narrowly required DOM input facts without duplicate dispatch.
- [x] [parallel] r[subwayrat_web_renderer.extended_browser_input.scenario] Test wheel, drag/cancel/capture loss, modifiers, touch, focus, committed composition, repeat rejection, unknown source, and duplicate-event prevention.
- [x] [serial] r[subwayrat_web_renderer.browser_lifecycle] Add an idempotent mount handle owning terminal/backend, measurement observer, listeners, redraw registration, capture, host association, and unmount cleanup.
- [x] [parallel] r[subwayrat_web_renderer.browser_lifecycle.scenario] Test repeated mount/unmount, detached host, registration/backend failure, active capture cleanup, and post-unmount callbacks producing no state change.

## Phase 3: Browser evidence and closeout

- [x] [serial] r[subwayrat_web_renderer.extended_input_evidence] Extend the browser harness with measured resize, wheel, drag/cancel, focus, available Meta/touch/composition, and unavailable-capability scenarios.
- [x] [parallel] r[subwayrat_web_renderer.extended_input_evidence.scenario] Prove pure fallback, event dispatch without accepted state, stale geometry, duplicate routes, and leaked listeners cannot satisfy runtime evidence.
- [x] [serial] r[subwayrat_web_renderer.extended_input_verification] Update full-mouse/input/parity matrices, exact capability reasons, docs, receipts, target dependencies, and run WASM link/bundle/browser plus native regression and Cairn gates.
