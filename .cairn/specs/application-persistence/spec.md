

## Requirements

### Requirement: Application-owned persistence boundary

r[application_persistence.boundary] Persistence MUST be owned by an application or private imperative adapter, and Ratcore plus reusable renderer components MUST remain independent of Amethystate handles, storage backends, filesystem watchers, browser storage handles, and persistence executors.

#### Scenario: Reusable cores remain storage-free

r[application_persistence.boundary.scenario]
- GIVEN a native, Tauri, or browser application enables persistence
- WHEN dependency direction and public APIs are inspected
- THEN storage dependencies and handles MUST terminate in the app/adapter boundary, while reusable components consume plain props, typed intents, models, projections, or diagnostics.

### Requirement: Durable data inventory

r[application_persistence.inventory] The system MUST classify candidate fields as durable, transient, sensitive, renderer-local, live-session-only, or unsupported before adding them to a persisted schema, and every persisted slice MUST name an application consumer, version owner, reset policy, and retention purpose.

#### Scenario: Transient and sensitive state is not persisted accidentally

r[application_persistence.inventory.scenario]
- GIVEN workspace models, renderer state, terminal/process state, preferences, and history are considered for persistence
- WHEN the inventory is approved
- THEN focus captures, renderer caches, diagnostics, animation progress, PTY/process handles, live-only IDs, and unapproved secrets MUST be excluded or explicitly rejected.

### Requirement: External authority is not shadow-persisted

r[application_persistence.external_authority] A Rats application or frontend MUST classify daemon/service-owned snapshots, identities, revisions, policy, process/job state, focus/input/capture state, recovery, and authorization as externally authoritative and MUST NOT persist or restore them as a competing canonical application snapshot; only explicitly frontend-local preferences with a named owner and conflict/reset policy MAY be stored.

#### Scenario: Tile frontend cannot restore daemon state from Rats storage

r[application_persistence.external_authority.scenario]
- GIVEN a Tile frontend renders daemon-owned workspace, resource, buffer, view, action/keymap, focus, process/job, revision, and recovery facts
- WHEN the Rats persistence inventory and adapter evaluate those fields
- THEN canonical facts MUST be excluded, restart MUST obtain a fresh daemon/protocol snapshot, mutations MUST remain revision-fenced Tile commands, and any permitted local preference association MUST neither create the referenced Tile object nor claim lifecycle, recovery, or authorization authority.

### Requirement: Versioned durable snapshot contract

r[application_persistence.snapshot_contract] Persisted application data MUST use explicit versioned DTOs and validated mappings that separate durable identity and settings from live session identity and renderer resources.

#### Scenario: Durable snapshot restores safely

r[application_persistence.snapshot_contract.scenario]
- GIVEN a supported durable snapshot contains unique persisted IDs and valid values
- WHEN it is mapped into application state with explicit live-ID allocation
- THEN durable structure and preferences MUST be restored deterministically, live IDs MUST be regenerated or supplied by the session, and no terminal, browser, Dioxus, Ratatui, process, or filesystem handle may appear in the snapshot.

#### Scenario: Invalid durable snapshot is atomic

r[application_persistence.snapshot_contract.validation]
- GIVEN a snapshot has duplicate durable IDs, unknown versions or enum values, malformed fields, impossible geometry, or unsupported data
- WHEN mapping or validation runs
- THEN the system MUST reject it before mutating accepted domain state and MUST retain the original bytes or recovery path instead of silently overwriting them.

### Requirement: Bounded Amethystate adapter pilot

r[application_persistence.amethystate_adapter] The initial Amethystate integration MUST be pinned, private or feature-gated, native-first, configured with explicit storage features, and expose typed load, save, migration, drift, subscription, flush, and failure outcomes without making Amethystate the authoritative domain model.

#### Scenario: Native pilot persists an accepted slice

r[application_persistence.native_pilot]
- GIVEN an application enables the native persistence pilot with an isolated store
- WHEN an accepted durable setting or layout changes and the application closes and reopens
- THEN the adapter MUST save and flush the versioned DTO, reload it through the typed message boundary, and provide a reset path without changing deterministic no-storage showcase behavior.

### Requirement: Migration and drift safety

r[application_persistence.migration_safety] Clean initialization, supported migration chains, missing migration steps, future stored versions, schema drift, corrupt data, write failure, and flush failure MUST have deterministic outcomes that do not partially mutate or destructively replace previously accepted durable state.

#### Scenario: Incompatible schema fails closed

r[application_persistence.migration_safety.scenario]
- GIVEN stored data is from a future version, lacks a required migration, is corrupt, or disagrees with the accepted schema
- WHEN the adapter opens the store
- THEN it MUST return a stable diagnostic and safe fallback or recovery action, MUST NOT partially restore the model, and MUST NOT overwrite the incompatible source automatically.

### Requirement: Persistence changes use application messages

r[application_persistence.message_bridge] Loads, external writes, migration/drift reports, save completion, and storage failure MUST enter authoritative state through typed application messages, while accepted domain changes request persistence through declarative effects.

#### Scenario: External change does not create an echo loop

r[application_persistence.message_bridge.scenario]
- GIVEN local and external writers may update the same durable field
- WHEN subscriptions deliver changes
- THEN source or generation metadata MUST suppress same-source feedback, identical accepted values MUST not trigger unbounded rewrites, and external accepted values MUST still pass through validation and update logic.

### Requirement: Truthful standalone browser storage

r[application_persistence.browser_storage] A standalone browser storage API MUST actually read and write its documented browser backend or expose an explicit unsupported/error state and in-memory fallback; it MUST NOT claim persistence while ignoring the backend.

#### Scenario: Browser storage is available or visibly degraded

r[application_persistence.browser_storage.scenario]
- GIVEN browser storage is available, absent, denied, full, or contains malformed data
- WHEN a component initializes and updates a stored value
- THEN it MUST read/write valid data when available or surface deterministic fallback/error status while preserving usable in-memory state and avoiding panic.

### Requirement: Persistence source adoption record

r[application_persistence.source_adoption] The system MUST record the reviewed Amethystate revision, package versions, license, MSRV, selected features/backend, platform limits, dependency impact, and promotion criteria before the pilot becomes a public or default dependency.

#### Scenario: Pilot remains reversible

r[application_persistence.promotion]
- GIVEN the bounded pilot has compatibility, migration, failure, and dependency evidence
- WHEN maintainers evaluate promotion
- THEN they MUST explicitly promote, revise, or remove the adapter, and unresolved public API or platform constraints MUST require a follow-up Cairn rather than becoming an implicit default.

### Requirement: Persistence security boundary

r[application_persistence.security] The initial persistence schema MUST exclude credentials, access tokens, raw terminal output, unrestricted environment data, and process handles unless a separate approved security and retention policy covers storage, redaction, export, and deletion.

#### Scenario: Schema review rejects unapproved sensitive fields

r[application_persistence.security.scenario]
- GIVEN a new durable field may contain sensitive or process-owned data
- WHEN schema review runs
- THEN the field MUST be rejected by default and the accepted schema MUST remain unchanged until an explicit policy is approved.

### Requirement: Application persistence verification

r[application_persistence.verification] The persistence pilot MUST publish DTO mapping, external-authority classification, migration/failure, subscription/echo, flush, browser truthfulness, security, dependency-direction, focused target, lint, and Cairn evidence before promotion is considered.

#### Scenario: Persistence evidence does not overclaim support

r[application_persistence.verification.scenario]
- GIVEN the native pilot and browser behavior have been evaluated
- WHEN closeout validation runs
- THEN evidence MUST name the exact storage backend, package versions, target scope, tested failure cases, deterministic no-storage mode, and unresolved blockers and MUST NOT claim standalone browser Amethystate support or public/default dependency status without separate proof.

### Requirement: Browser storage runtime capability matrix

r[application_persistence.browser_runtime_matrix] The system MUST classify missing, valid initial read, changed write, reload, clear, malformed data, denied/security failure, quota failure, unavailable storage, and origin mismatch as direct, simulated, unsupported, or untested for the exact browser adapter and MUST include reasons and next actions for non-direct rows.

#### Scenario: Simulated failure remains simulated

r[application_persistence.browser_runtime_matrix.scenario]
- GIVEN codec/unit tests simulate denial or quota failure or the package only compiles for WASM
- WHEN browser runtime support is summarized
- THEN those results MUST NOT be labeled direct mounted evidence and unresolved browser behavior MUST remain partial, unsupported, or untested.

### Requirement: Production-linked storage runtime fixture

r[application_persistence.browser_runtime_fixture] A focused evidence fixture SHALL mount the production `use_local_storage_checked` hook for one bounded frontend-local preference and SHALL NOT hand-author another storage implementation, persist externally authoritative state, or expose unrestricted stored content.

#### Scenario: Malformed storage is preserved on mount

r[application_persistence.browser_runtime_fixture.scenario]
- GIVEN the fixed fixture key contains malformed JSON before the production hook mounts
- WHEN Dioxus initializes and runs its first effects
- THEN in-memory fallback and decode-failed status MUST be observable, the malformed source MUST remain unchanged, and no write may occur until an explicit accepted local change.

### Requirement: Direct mounted browser storage behavior

r[application_persistence.browser_runtime_behavior] Direct runtime support MUST exercise the real selected Web Storage backend through a mounted Dioxus lifecycle for valid preseed, explicit changed-value write, same-origin reload, clear/missing, malformed preservation, and every failure case marked direct.

#### Scenario: Changed value survives same-origin reload

r[application_persistence.browser_runtime_behavior.scenario]
- GIVEN a fresh isolated browser origin and mounted production hook
- WHEN the fixture performs an explicit accepted value change and the page reloads on the same origin
- THEN the browser backend MUST contain the encoded value, the remounted hook MUST read it, and status MUST reflect availability without a second implementation supplying the value.

### Requirement: Bounded browser storage receipts

r[application_persistence.browser_runtime_receipts] Runtime receipts MUST contain exact target, browser, adapter, source/fixture hash, origin class, scenario, bounded value/status class, result, freshness, and non-claims while excluding raw arbitrary storage, exception text, browser profiles, paths, timestamps, credentials, and user content.

#### Scenario: Wrong context invalidates receipt

r[application_persistence.browser_runtime_receipts.scenario]
- GIVEN a receipt is stale, copied, from another origin/key/browser/adapter, missing a required scenario, or follows unexpected mutation, timeout, console/runtime failure, or cleanup failure
- WHEN it is validated
- THEN it MUST be non-passing and MUST NOT update the browser storage capability matrix.

### Requirement: Browser storage runtime boundary

r[application_persistence.browser_runtime_boundary] Web Storage handles, browser exceptions, automation clients, DOM/Dioxus runtime handles, and fixture lifecycle MUST remain in the target adapter/evidence shell and MUST NOT enter Ratcore, durable DTOs, reusable component state, or downstream authority domains.

#### Scenario: Storage success grants no external authority

r[application_persistence.browser_runtime_boundary.scenario]
- GIVEN a frontend-local preference reads and writes successfully
- WHEN application/downstream state is restored or mutated
- THEN the result MUST NOT create, repair, authorize, or recover an externally authoritative object and restart MUST still obtain fresh canonical downstream snapshots.

### Requirement: Browser storage runtime verification

r[application_persistence.browser_runtime_verification] Validation MUST include native hook tests, exact WASM compile/build, repeated isolated mounted scenarios, malformed/no-overwrite checks, direct-versus-simulated capability validation, artifact privacy/freshness, dependency/authority boundaries, and missing-infrastructure negatives.

#### Scenario: Browser storage claim remains narrow

r[application_persistence.browser_runtime_verification.scenario]
- GIVEN all direct scenarios pass in one exact browser
- WHEN closeout is published
- THEN support MUST remain limited to the selected Web Storage adapter, origin/lifecycle, DTO, and scenarios and MUST NOT imply Amethystate browser support, database durability, secrets, sync, every quota/private-mode policy, all engines, downstream recovery, or release readiness.
