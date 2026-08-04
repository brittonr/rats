## Phase 1: Bundle and asset inventory

- [x] [serial] r[browser_delivery_evidence.manifest] Define and generate per-entrypoint delivery manifests with exact tools/commands, file roles, hashes, sizes, media types, base paths, external URLs, and non-claims.
- [x] [parallel] r[browser_delivery_evidence.manifest.scenario] Reject absolute/private paths, unknown files/roles, stale hashes, missing entrypoints, malformed MIME, development-only assets, and copied manifests.
- [x] [serial] r[browser_delivery_evidence.self_contained_assets] Remove or classify external runtime assets, add immutable source/license records for vendored assets, and define system fallback policy.
- [x] [parallel] r[browser_delivery_evidence.self_contained_assets.scenario] Prove maintained bundles load with outbound network denied and an injected CDN/absolute/ambient asset reference fails.

## Phase 2: Release and deployment budgets

- [x] [serial] r[browser_delivery_evidence.release_budgets] Add pinned release build/optimizer/compression commands and reviewed per-role raw/compressed size budgets for each entrypoint.
- [x] [parallel] r[browser_delivery_evidence.release_budgets.scenario] Test repeated normalized builds plus seeded WASM/JS/CSS/font/total overages, stale tools, missing optimizer, and unreviewed budget changes.
- [x] [serial] r[browser_delivery_evidence.deployment_paths] Add root and configured subpath serving with exact MIME and selected restrictive header/CSP compatibility checks.
- [x] [parallel] r[browser_delivery_evidence.deployment_paths.scenario] Reject broken public paths, wrong MIME, missing files, unexpected inline/eval/network needs, and header compatibility relabeled as security proof.

## Phase 3: Exact browser engines and closeout

- [x] [serial] r[browser_delivery_evidence.engine_matrix] Define exact browser-engine cells and evaluate one second engine with entrypoint-specific render, interaction, effect, failure, and cleanup scenarios.
- [x] [parallel] r[browser_delivery_evidence.engine_matrix.scenario] Prove Chromium receipts, screenshots, semantic tests, or partial second-engine runs cannot satisfy another engine's runtime cell.
- [x] [serial] r[browser_delivery_evidence.verification] Add the fail-closed delivery profile/CI, publish manifests and bounded receipts, update portal/portability docs, and run development/browser/native regressions plus Cairn gates and strict validation.
