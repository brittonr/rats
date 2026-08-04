# Versioned application persistence pilot

## Decision

**Retain the native adapter as a private experimental app-shell harness and keep public adoption deferred.** The pilot proves a bounded v2 DTO/migration/message contract and an isolated pinned Amethystate Redb backend. It does not add Amethystate to root workspace metadata, Ratcore, reusable widgets, Meteorite defaults, or the standalone browser bundle.

The resettable native consumer is `tools/application-persistence-pilot`: it accepts an explicit `--store PATH`, optionally writes reset defaults with `--reset`, and flushes before close. It is a private conformance/app-shell harness, not a supported user configuration service. A follow-up is required before wiring persistence into the maintained `rat-showcase` executable or publishing an application persistence API.

## State planes and inventory

`docs/generated/application-persistence/state-inventory.tsv` assigns every candidate one owner and disposition:

1. Ratcore/application domain state changes only through typed messages and reducers.
2. Renderer-local signals, focus/capture, hit maps, caches, lifecycle handles and animation progress are transient.
3. Dedicated versioned DTOs contain only explicitly admitted durable settings and shape.
4. Daemon/service state remains externally authoritative and is refreshed through its protocol.

The v2 pilot stores theme choice, reduced-motion preference, at most 16 bounded durable workspace IDs/names, and an optional frontend-local wrap preference associated with a currently valid downstream stable reference. It excludes session/live IDs, terminal/process handles, focus/capture, caches, diagnostics, animation, raw terminal output, credentials and arbitrary environment data. Loading regenerates live IDs from an explicitly supplied new session ID.

Keybinding overrides, docking presets, token overrides and command history are deferred: they either have no named app-shell consumer, already have a separate DTO owner, or need a sensitive retention/export/delete decision. Presence in a render model never makes a field durable.

## Version and migration contract

The raw JSON envelope requires a numeric version and rejects unknown fields. Version 2 uses closed theme values, bounded collections/text and unique validated durable IDs. Validation completes before a `LiveApplicationState` is returned.

The pilot includes one explicit v1-to-v2 migration for legacy theme strings and workspace names. Missing migration policy, future versions, malformed JSON, unknown fields/schema drift, invalid enums/text, duplicate IDs and stale external references return stable content-free diagnostics. They do not partially return state or automatically overwrite recovery bytes.

`docs/generated/application-persistence/corpus.tsv` records clean install, round trip, migration, missing/future/corrupt/drift/duplicate/stale cases, native backend failures, message feedback and browser status evidence.

## Native Amethystate adapter

The isolated manifest pins:

```toml
amethystate = { git = "https://github.com/uniproc-dev/amethystate.git", rev = "9cabc9cb03a77e2de973351cf2bb454ea6d62dd4", default-features = false, features = ["redb"] }
```

The reviewed source is tag `v0.9.3`, MIT, workspace MSRV 1.90.0. The harness resolves `amethystate 0.9.3`, `amethystate-core 0.9.3`, `amethystate-macros 0.9.3`, and `redb 4.1.0`. Parser/Serde, Redb, tracing, UUID, migration and macro dependencies remain in the standalone non-published workspace.

`StoredPilotSnapshot` uses Amethystate persistent-only mode. `NativePersistenceAdapter::open` calls `StoreBuilder::build_with_report`, rejects migration component failures and schema drift, then uses typed `load_with`, immediate/lazy mutation and explicit `save` on flush/close. This matters because reviewed `StoreBuilder::build()` discards the migration report and the Redb `Drop` implementation ignores close failure. The checked adapter does neither.

The store receives only an already validated versioned JSON payload. Amethystate does not become domain-state authority and its generated macro types do not cross the private adapter. Temporary Redb tests cover clean open, lazy save, explicit close/flush and reopen; an invalid location returns a content-free `OpenFailed` diagnostic.

`docs/generated/application-persistence/source-audit.tsv` records features, MSRV, macro surface, migration behavior, flush/watcher behavior and dependency scope. No upstream source was copied.

## Message and feedback boundary

`PersistenceBridge` maps load/save/external/flush facts into typed messages/effects. Local saves receive monotonic adapter-owned generations. A matching local callback is suppressed, identical external content is ignored, and distinct external content becomes `ExternalChanged(payload)` for the application reducer—it never mutates a model directly. Dropped subscription scope returns `SubscriptionInactive`; restart begins with no assumed accepted value.

The persistent-only Redb harness intentionally does not install an ambient watcher or polling loop. A maintained app may explicitly feed backend/source events into this bridge, but scheduling and reducer/effect ownership remain app-local. Rapid writes remain finite generations; no clock or random source participates in semantic decisions.

## Standalone browser truthfulness

`met-hooks::use_local_storage_checked` now returns a Dioxus value signal plus `BrowserPersistenceStatus`. On `wasm32`, the hook calls `window.localStorage`, reads JSON on mount, and writes changed values. Missing, denied, malformed/decode and write/quota-like failures are distinct. Malformed stored bytes are not overwritten merely by mounting the hook. On non-WASM targets the signal is in-memory and explicitly `Unsupported`.

The legacy `use_local_storage` convenience shape remains but delegates to the checked hook; callers requiring persistence evidence must consume status. `web-sys` is target-gated to `met-hooks` on `wasm32`. Native unit tests cover codec/status outcomes and simulated denied/quota/write failure, and the exact WASM package compiles. The focused `met-storage-runtime-fixture` now mounts this production hook in exact Chromium. Direct repeated evidence covers missing/clear state, valid preseed, explicit changed-value write, a second same-origin mounted document reading that write, and malformed-source preservation. Denied/security, quota, and unavailable-backend failures remain visibly simulated, and wrong-origin transfer remains untested; see the capability matrix and receipt below.

Reviewed `amethystate-dioxus 0.7.0` compiles in the native private harness, but resolves Dioxus 0.7.10 beside the workspace's 0.7.9, its WASM storage type is Tauri-only, and its preload macro includes panic-based initialization. It is therefore not adopted into standalone Meteorite or the browser hook. Native/Tauri adoption remains a separate follow-up with an application error boundary.

## External authority

`docs/generated/application-persistence/authority-matrix.tsv` enforces the owner-relative rule. A frontend may persist only a named local preference and, when the downstream contract permits, associate it with a stable external reference. Restart first obtains the fresh external snapshot; a stale reference rejects.

The pilot rejects canonical resource/buffer/view objects, revisions, action/keymap policy, focus/input/capture, process/jobs, recovery and authorization. It never reconstructs, repairs, polls, mutates or authorizes downstream state. Successful local load is not protocol refresh or recovery evidence.

## Security and lifecycle

The v2 schema contains no secrets, credentials, raw terminal/process output, process IDs/handles or unrestricted environment values. Reset writes documented safe defaults. The private harness has no export UI; broader retention/export/delete semantics are a promotion prerequisite. Deleting the explicitly selected private store remains the harness/application owner's operation.

## Closeout evidence

The native pilot profile passes 11 isolated native tests, native reset/flush execution, strict all-target harness Clippy, 12 `met-hooks` tests, strict `met-hooks` Clippy, and `wasm32-unknown-unknown` compilation. The separate `browser-persistence-runtime` profile adds one evidence-fixture unit test, six browser-harness self-tests, an exact Dioxus WASM bundle, and two independent exact-Chromium passes over five mounted scenarios. Root metadata, hygiene and maintained `all` pass without adding Amethystate to runtime metadata. Strict Cairn validation reports all 18 tasks complete with no issues or findings.

The fail-closed workspace quality run still reports the existing stable IDs absent from `tools/octet-baseline-stable-ids.txt`, while the touched `met-hooks` storage/API slice has zero current Octet findings. The isolated standalone harness is outside root Octet metadata and passes strict Clippy. No baseline or lint was weakened.

The accepted requirements are `cairn/specs/application-persistence/spec.md`; completed planning/task evidence is archived under `cairn/archive/2026-08-02-pilot-versioned-application-persistence/`.

## Validation and evidence boundary

```bash
./tools/check-workspace.sh application-persistence
```

The profile validates checked artifacts and dependency pins, formats/tests/strict-Clippy-checks the isolated native harness, runs native and WASM `met-hooks`, checks package/dependency direction and forbidden durable fields, exercises reset/flush in a temporary store, and verifies root metadata/hygiene integration without adding the harness to runtime defaults.

Passing `application-persistence` supports the tested private native DTO/store/message boundary and compiled target-gated browser adapter. Passing the additional heavy profile below supports only its direct same-origin Web Storage scenarios:

```bash
./tools/check-workspace.sh browser-persistence-runtime
```

The checked capability matrix is [`generated/browser-persistence-runtime/capabilities.tsv`](generated/browser-persistence-runtime/capabilities.tsv), and its bounded exact-browser receipt is [`generated/browser-persistence-runtime/receipt.json`](generated/browser-persistence-runtime/receipt.json). Raw DOM, browser profiles, console text, stored bytes, random ports, and absolute paths remain ignored under `target/`.

Neither profile proves cross-device sync, cloud/collaborative conflict handling, Tauri integration, arbitrary corruption recovery, secret storage, daemon recovery, downstream compatibility, public API stability, every browser/private-mode/quota policy, database durability, or release readiness.
