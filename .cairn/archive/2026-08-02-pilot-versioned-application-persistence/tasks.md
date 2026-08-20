## Phase 1: Inventory and dependency gate

- [x] [serial] r[application_persistence.inventory] Classify current theme, keybinding, docking, workspace, command-history, preference, transient, sensitive, and externally authoritative fields; name a real native pilot consumer and explicitly defer unowned schemas.
- [x] [serial] r[application_persistence.source_adoption] Pin and audit the reviewed Amethystate release/revision, Dioxus compatibility, MSRV, selected backend/features, resolved dependency tree, native/wasm scope, macro surface, license, and shutdown/watcher behavior.
- [x] [parallel] r[application_persistence.boundary] Add dependency-direction checks proving Ratcore and reusable component/widget defaults do not depend on Amethystate, storage backends, file watchers, or browser APIs.
- [x] [serial] r[application_persistence.external_authority] Inventory daemon/service-owned state visible to downstream frontends and define the narrow frontend-local preference exception without persisting canonical external objects, revisions, policy, process/job, focus/input/capture, recovery, or authorization state.
- [x] [parallel] r[application_persistence.external_authority.scenario] Test rejection of a Tile-shaped canonical snapshot, explicit protocol refresh after restart, optional bounded preference association to a caller-owned stable ID, stale reference handling, and absence of shadow restore/mutation authority.

## Phase 2: Durable contract and native pilot

- [x] [serial] r[application_persistence.snapshot_contract] Define versioned pilot DTOs and pure mappings that separate durable IDs/settings from live IDs, handles, focus/capture, diagnostics, animation, renderer caches, and process state.
- [x] [parallel] r[application_persistence.snapshot_contract.scenario] Add positive round-trip/default tests and negative duplicate-ID, unknown-version, malformed-enum, impossible-layout, and unsupported-field tests with atomic no-change behavior.
- [x] [serial] r[application_persistence.amethystate_adapter] Implement a private/native Amethystate adapter with explicit backend features, temporary-store tests, persistent-only Ratatui mode, typed load/save/report outcomes, and explicit flush/close.
- [x] [parallel] r[application_persistence.migration_safety] Add clean-install, v1-to-v2 chain, missing-step, future-version, schema-drift, corrupt-payload, failed-write, and failed-flush evidence without destructive automatic overwrite.
- [x] [serial] r[application_persistence.message_bridge] Route load, external change, save completion/failure, migration, and drift outcomes through application messages/effects with source-aware echo suppression.
- [x] [parallel] r[application_persistence.message_bridge.scenario] Test local write, external write, identical value, same-source callback, subscription drop, rapid update, and restart behavior without out-of-band model mutation or feedback loops.
- [x] [serial] r[application_persistence.native_pilot] Wire one resettable native app-shell pilot for an accepted durable slice and ensure deterministic showcase/test runs use isolated or disabled storage.

## Phase 3: Dioxus and browser truthfulness

- [x] [serial] r[application_persistence.amethystate_adapter] Evaluate `amethystate-dioxus` only in a native/Tauri harness, map hook/provider failures to an application error boundary, and record why standalone browser WASM is separate.
- [x] [serial] r[application_persistence.browser_storage] Replace the placeholder browser local-storage behavior with actual target-gated reads/writes or expose an explicit unsupported/error state and truthful in-memory fallback.
- [x] [parallel] r[application_persistence.browser_storage.scenario] Add browser-focused evidence for initial read, write, malformed JSON, missing key, storage denial/quota failure where practical, and fallback without a false persistence claim.

## Phase 4: Verification and promotion decision

- [x] [parallel] r[application_persistence.security] Verify the pilot schema excludes secrets, credentials, terminal/process handles, externally authoritative snapshots, raw environment data, and other unapproved sensitive fields; document reset/export/delete behavior.
- [x] [serial] r[application_persistence.verification] Run focused adapter, `rat-showcase`, applicable Meteorite/browser, Ratcore, metadata, dependency-boundary, hygiene/quality, and Cairn checks; record migration artifacts and blockers.
- [x] [serial] r[application_persistence.promotion] Decide whether to promote, revise, or remove the private Amethystate adapter based on the pilot; public API adoption requires a follow-up Cairn if compatibility or backend policy remains unsettled.