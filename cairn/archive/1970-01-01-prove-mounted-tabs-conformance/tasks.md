## Phase 1: Source, baseline, and scenario contract

- [x] [serial] r[mounted_tabs_conformance.source_audit] Pin Freya revision `e4d1b0df75db17206717fc697652c134fff59365`, audit `freya-testing` and relevant licenses/dependencies, record independently adapted concepts and rejected coupling, and declare copied source/test regions as none.
- [x] [parallel] r[mounted_tabs_conformance.source_audit.scenario] Prove no Freya/Skia/Torin/Ragnarok/Freya-testing dependency or source region enters Cargo metadata, Ratcore, reusable crates, fixtures, or generated receipts.
- [x] [serial] r[mounted_tabs_conformance.baseline] Inventory existing tabs shared authority, maintained adapter/component paths, target/evidence roles, semantic and adapter hashes, physical/runtime focus gaps, current package checks, and exact pre-change receipts.
- [x] [parallel] r[mounted_tabs_conformance.baseline.scenario] Reject a baseline that treats semantic hashes, DOM records, `TestBackend`, screenshots, Iced, or stale artifacts as mounted maintained-adapter focus evidence.
- [x] [serial] r[mounted_tabs_conformance.scenarios] Define and validate the closed versioned tabs-only mounted scenario manifest over stable accepted tabs, semantic, focus, target, and adapter identities.
- [x] [parallel] r[mounted_tabs_conformance.scenarios.scenario] Add horizontal manual/automatic, vertical, disabled/hidden, pointer ordering, focus entry/loss, stale/unsupported, remount/repair, and cleanup cases plus malformed duplicate/unknown/excessive/stale/impossible seeds.

## Phase 2: Production-path renderer fixtures

- [x] [serial] r[mounted_tabs_conformance.production_path] Make both fixtures construct existing accepted tabs data, invoke the production adapters/components, consume `TabsProjection`, and route proposals through explicit caller `CommitSelection` without alternate reduction or direct model mutation.
- [x] [parallel] r[mounted_tabs_conformance.production_path.scenario] Prove focus changes, proposal/event order, manual selection preservation, automatic controlled commit, invalid-input preservation, and semantic identity agree with existing authoritative fixtures.
- [x] [serial] r[mounted_tabs_conformance.meteorite_driver] Add a focused Dioxus web fixture and browser driver that mount the production Meteorite tabs path, deliver key/pointer events, and correlate actual DOM focus to stable fixture semantic identities.
- [x] [parallel] r[mounted_tabs_conformance.meteorite_driver.scenario] Exercise mount/readiness, Arrow/Home/End/Enter, pointer, focus/blur, disabled/hidden, stale/unsupported, remount, browser/protocol failure, ambiguous correlation, timeout, and idempotent cleanup without DOM-text fallback.
- [x] [serial] r[mounted_tabs_conformance.subwayrat_driver] Add a focused native terminal fixture and standalone PTY driver that route concrete Crossterm events through `SubwayTabsAdapter`, render `ProjectedTabBar` through Ratatui, and observe accepted generation/focus presentation on the exact admitted target.
- [x] [parallel] r[mounted_tabs_conformance.subwayrat_driver.scenario] Exercise the same bounded interaction objectives plus PTY setup, resize/readiness, early exit, malformed input, timeout, source closure, cleanup, and rejection of regular-file or `TestBackend` substitution as direct runtime evidence.

## Phase 3: Deterministic receipts and evidence policy

- [x] [serial] r[mounted_tabs_conformance.settlement] Implement explicit mount, accepted-generation, rendered-frame, and cleanup markers with finite external lifecycle deadlines and no delay/timestamp in semantic success or normalized bytes.
- [x] [parallel] r[mounted_tabs_conformance.settlement.scenario] Compare repeated browser and PTY runs byte-for-byte and reject sleep-only readiness, stale-file fallback, missing markers, timeout, post-cleanup mutation, and nondeterministic normalized material.
- [x] [serial] r[mounted_tabs_conformance.receipts] Generate bounded target-specific receipts with scenario/source/target/adapter/event-class identities, initial/final generations, selected/focused IDs, ordered transitions, semantic hash, focus observation, diagnostics, cleanup, and canonical body hash.
- [x] [parallel] r[mounted_tabs_conformance.receipts.scenario] Reject wrong source/target/adapter/evidence class, duplicate or missing events, incorrect order/state/hash, ambiguous focus, overflow, stale bytes, unsupported target, and relabeling as visual, hardware, screen-reader, assistive-action, or cross-platform evidence.
- [x] [parallel] r[mounted_tabs_conformance.privacy] Enforce finite fixture-owned IDs and closed fields while excluding raw DOM/HTML/accessibility objects, terminal bytes, screenshots, arbitrary labels, paths, environment, credentials, handles, timestamps, process output, and unrestricted diagnostics.
- [x] [parallel] r[mounted_tabs_conformance.privacy.scenario] Seed unexpected text, raw protocol/terminal material, unknown fields, and node/event/text/diagnostic/artifact overflow; prove rejection is content-free and cannot reuse a prior receipt.

## Phase 4: Boundaries, documentation, and verification

- [x] [parallel] r[mounted_tabs_conformance.boundary] Prove Ratcore and reusable/default component graphs gain no renderer, browser automation, PTY/process, executor, clock, filesystem, Freya, Skia, inspector, arbitrary query, callback, or platform-object authority.
- [x] [parallel] r[mounted_tabs_conformance.boundary.scenario] Build ordinary packages with browser/PTY tooling absent and prove mounted focus observations cannot mutate action authorization, execute effects, persist state, attach downstream identity, or expand maintained target scopes.
- [x] [serial] r[mounted_tabs_conformance.verification] Add focused policy and direct-runtime workspace profiles; update headless, renderer-parity, host/evidence, browser/terminal, generated receipt, and workspace-validation documentation; run exact format/test/build/browser/PTY/boundary/quality/Cairn checks.
- [x] [parallel] r[mounted_tabs_conformance.verification.scenario] Verify closeout advances only fresh exact mounted tabs cells and leaves visual parity, hardware input, terminal-native accessibility, screen readers, assistive actions, other browser/OS targets, unrelated components, native renderer promotion, and whole-product support explicitly unclaimed.

## Validation notes

- `tools/check-mounted-tabs-conformance.sh runtime` passed focused shared/adapter tests, exact WASM build, twice-run pinned-Chromium focus/remount/cleanup, twice-run Linux PTY concrete-input/render/cleanup, deterministic checked receipts, privacy, and failure-path checks.
- `./tools/check-workspace.sh hygiene` passed.
- `./tools/check-workspace.sh quality` ran and remains fail-closed on 4,256 workspace findings (2,114 unique unbaselined IDs across 145 files), including unbaselined findings in the new mounted scenario module; no baseline, lint, or stable-ID policy was weakened for closeout.
