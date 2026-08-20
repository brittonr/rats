## Phase 1: Unified fixture catalog

- [x] [serial] r[arlan_vault_showcase.catalog] Register exactly 39 stable `vault.<slug>` fixtures by joining the reference manifest, accepted port catalog, implementation/source receipts, renderer target policy, and attribution data.
- [x] [parallel] r[arlan_vault_showcase.catalog.scenario] Reject missing/duplicate/unknown slugs, stale checksums, absent implementation receipts, wrong batch ownership, invalid renderer scopes, and copied source without notice disposition.
- [x] [serial] r[arlan_vault_showcase.states] Add defining normal states plus applicable reduced-motion, missing-resource, denied-capability, malformed/oversized, and unsupported-renderer states with bounded controls and diagnostics.

## Phase 2: Renderer-owned showcase surfaces

- [x] [parallel] r[arlan_vault_showcase.surfaces] Add a Vault section to `rat-showcase` driven by shared fixtures, preserving approximate/static/unsupported rows and terminal divergence reasons.
- [x] [parallel] r[arlan_vault_showcase.surfaces] Add a Vault gallery to `met-showcase` driven by the same fixture identities/controls/states with Meteorite-owned DOM/CSS/SVG/Canvas/WebGL presentation.
- [x] [parallel] r[arlan_vault_showcase.surfaces.scenario] Extend browser portal/Ratzilla facts without presenting the Ratatui-buffer browser target as an independent graphics adapter.
- [x] [serial] r[arlan_vault_showcase.accessibility] Add descriptions, focus/keyboard paths, reduced-motion/static state, decorative semantics, scheduling/resource teardown, and visible unsupported reasons to both surfaces.

## Phase 3: Evidence and generated documentation

- [x] [serial] r[arlan_vault_showcase.evidence] Generate per-fixture/target support and evidence rows distinguishing semantic, compile, snapshot, mounted runtime, screenshot, and exact platform/GPU grades with BLAKE3 artifact manifests.
- [x] [parallel] r[arlan_vault_showcase.evidence.scenario] Add stale source/command/profile/target/artifact, complete-without-runtime, approximation-as-exact, hidden-unsupported, and cross-target promotion negative fixtures.
- [x] [parallel] r[arlan_vault_showcase.runtime] Capture representative direct receipts for terminal cells, Canvas, DOM/CSS, fixed WebGL setup/context events, capability/media denial, reduced motion, missing resources, and teardown; leave multipass, SVG, physical keyboard/pointer, driver-induced loss, screenshots, and other uncovered exact paths at their actual lower grade.
- [x] [serial] r[arlan_vault_showcase.docs] Publish the 39-row port matrix, source attribution, terminal divergence, accessibility/motion, resource requirements, evidence links, launch commands, and non-claims in generated docs and repository navigation.

## Phase 4: Program closeout

- [x] [serial] r[arlan_vault_showcase.verification] Run all three batch profiles, Ratcore/catalog tests, `rat-showcase`, `met-showcase`, Subwayrat web and Meteorite web builds, focused browser runtime suites, artifact freshness, dependency/authority/hygiene/quality checks, and Cairn gates before any all-ports completion claim.

## Current status

The exact 39-fixture catalog, six-state gallery, 117-row target matrix, both
renderer surfaces, deterministic Linux PTY and pinned-Chromium receipts,
artifact manifest, documentation, and non-promotion policy are complete.
Representative mounted paths do not promote per-effect or upstream visual
parity.

## Validation notes

- `tools/check-arlan-vault-runtime.sh runtime` passed the 39-fixture joins, 117 target rows, focused package tests, exact WASM build, deterministic Linux PTY/pinned-Chromium runs, cleanup/remount, artifact freshness, privacy, and infrastructure negatives.
- `./tools/check-workspace.sh hygiene` passed.
- `./tools/check-workspace.sh quality` ran and remains fail-closed on 4,256 workspace findings (2,114 unique unbaselined IDs across 145 files); no baseline, lint, or stable-ID policy was weakened for closeout.
