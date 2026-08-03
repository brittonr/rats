## Phase 1: Taxonomy and baseline inventory

- [x] [serial] r[host_portability.taxonomy] Define nominal renderer/host/target/capability/evidence vocabulary, exact support-status meanings, and compatibility projections without adding runtime availability detection.
- [x] [parallel] r[host_portability.taxonomy.scenario] Add browser-versus-native, equal-label nominal identity, cross-target, and architecture-scope tests that reject evidence promotion.
- [x] [serial] r[host_portability.inventory] Generate a deterministic inventory of every workspace package and relevant production, optional-feature, example, test, build-script, and evidence-harness slice with owner, role, target, defaults, and disposition.
- [x] [parallel] r[host_portability.inventory.scenario] Record and test mixed-package classifications for `rat-image`, example-only Crossterm use, WASM-gated browser APIs, app shells, and private evidence tools instead of flattening them to one package label.
- [x] [serial] r[host_portability.effects] Inventory filesystem, environment, process, network, clipboard, terminal, browser-global, clock, thread/executor, backend-event, and path-semantic coordinates with current owner and dependent migration.
- [x] [parallel] r[host_portability.effects.scenario] Add malformed/unclassified source and dependency seeds proving new ambient access, hidden target branches, missing owners, and silently widened defaults fail closed.

## Phase 2: Executable role and evidence policy

- [x] [serial] r[host_portability.roles] Implement pure role/dependency/effect policy values and validators for pure core, reusable library, backend adapter, application shell, and evidence harness surfaces.
- [x] [parallel] r[host_portability.roles.scenario] Test permitted in-memory allocation/`Duration`/supplied-data use and rejected reusable clock reads, environment discovery, filesystem/process/terminal acquisition, browser globals, and backend runtime features.
- [x] [serial] r[host_portability.capabilities] Define narrow capability/request/outcome ownership rules and inventory fields without introducing a universal platform trait, callback store, executor, or host handle in Ratcore.
- [x] [parallel] r[host_portability.capabilities.scenario] Test unsupported/denied capabilities, duplicate effect owners, OS-label fallback, callback/handle seeds, and downstream generation/authorization attachment requirements.
- [x] [serial] r[host_portability.claims] Implement ordered compile, native-test, native-runtime, and browser-runtime evidence grades plus supported/partial/unsupported/blocked/missing/failed/stale status aggregation.
- [x] [parallel] r[host_portability.claims.scenario] Test cross-compile-only, simulated, TestBackend, experimental, stale, failed, skipped, and missing evidence cannot satisfy stronger or unrelated scopes.

## Phase 3: Boundary rail and documentation

- [x] [serial] r[host_portability.verification] Add the focused host-portability boundary command and workspace profile covering policy tests, source/dependency checks, inventory and generated-document freshness, metadata, and Ratcore purity.
- [x] [parallel] r[host_portability.verification.scenario] Seed duplicate IDs, stale paths/features, unknown roles/targets, unowned effects, unsupported broad claims, and accidental downstream/runtime coupling, and prove deterministic content-free diagnostics.
- [x] [serial] r[host_portability.verification] Publish `docs/host-portability.md` and generated package/effect inventories with current blockers, dependent Cairns, exact commands/results, and explicit no-OS-support closeout language.
- [x] [serial] r[host_portability.verification] Run focused formatting/tests/lints, metadata, portability boundary, workspace hygiene/quality reporting, proposal/design/tasks gates, and strict Cairn validation without weakening existing renderer or authority policies.
