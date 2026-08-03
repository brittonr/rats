## Context

Ratcore intentionally has no filesystem, process, browser, clock, or async-runtime ownership. Its workspace model distinguishes durable persisted IDs from live IDs but does not serialize itself. Meteorite has Dioxus signals and a placeholder local-storage hook. Subwayrat contains isolated serialization helpers such as command-history JSON. Persistence must therefore be integrated as an imperative application service with tested mappings to pure models.

## State planes

1. **Authoritative domain state**: Ratcore or app model updated through typed messages and reducers.
2. **Renderer-local state**: Dioxus signals, Ratatui widget state, hit maps, focus/capture, caches, and lifecycle handles.
3. **Durable state**: versioned DTOs containing only accepted settings, layouts, overrides, and history selected by the application.
4. **Externally authoritative state**: daemon/service-owned snapshots, identities, revisions, policy, process/job state, and recovery facts consumed by a frontend but not owned or persisted by the Rats app shell.

Durable loads and external changes enter plane 1 as messages. Accepted domain transitions request writes as effects. Storage callbacks never mutate domain state directly. Plane 4 is refreshed and mutated only through its owning protocol/service; Rats persistence may retain explicit frontend-local preferences but never a shadow canonical copy.

## Decisions

### 1. Keep the persistence port app-owned

**Choice:** Define a typed load/save/subscribe/report seam in an app-shell or private adapter. Ratcore may expose pure snapshot-validation and mapping inputs/outputs only when they need no storage dependency. No reusable component accepts an Amethystate handle in its public API.

**Rationale:** Applications, not component libraries, own storage location, retention, migration policy, error presentation, and shutdown behavior.

### 2. Use explicit versioned DTOs

**Choice:** Persist dedicated DTOs instead of serializing live renderer/domain structs indiscriminately. Mappings validate duplicate durable IDs, unsupported layout versions, unknown enum values, missing required data, and impossible combinations before producing accepted domain commands.

**Rationale:** Dedicated DTOs prevent accidental persistence of live-only fields and decouple schema migration from in-memory refactors.

Initial candidate prefixes are:

- `rats.theme` for selected theme and user token overrides;
- `rats.keybindings` for action-ID keyed overrides;
- `rats.docking` for named durable layouts/presets;
- `rats.workspace` for durable workspace/tab/pane shape without live IDs or handles;
- `rats.history` for bounded non-sensitive command history.

The inventory may defer any prefix that lacks a real app-shell consumer.

### 3. Pilot Amethystate narrowly

**Choice:** Pin the reviewed release/revision in a native-only private adapter. Disable unneeded default features and select the storage backend explicitly. Use persistent-only mode for the Ratatui pilot. Evaluate `amethystate-dioxus` only in a native or Tauri Dioxus harness; do not add it to the standalone web showcase by default.

**Rationale:** Amethystate solves migration and subscription problems that should not be reimplemented, but the dependency is young and has backend/platform constraints. A private pilot limits public lock-in.

Before promotion, record:

- resolved package versions and duplicate dependency impact;
- MSRV/toolchain compatibility;
- native and applicable wasm target support;
- storage backend and file-location behavior;
- shutdown flush and watcher lifecycle;
- macro expansion/public API impact;
- license notices and release/version consistency.

### 4. Fail closed on incompatible durable data

**Choice:** A future schema version, missing migration, invalid migration result, corrupt payload, duplicate durable ID, or impossible layout does not partially mutate accepted domain state and is not overwritten automatically. The shell retains safe defaults or prior accepted state and emits a stable diagnostic with recovery options.

Schema drift is promoted from an Amethystate warning into visible application evidence. Intentional additive defaults may be accepted only by documented policy.

**Rationale:** Silently replacing or rewriting incompatible data destroys recovery information and conflicts with existing Rats fail-closed invariants.

### 5. Convert external writes into messages and suppress echoes

**Choice:** Amethystate source/instance metadata, or adapter-owned write generations where metadata is unavailable, identifies locally initiated writes. External accepted changes become typed reload messages. The adapter avoids writing the identical accepted snapshot back in a loop.

**Rationale:** Reactive persistence should not bypass reducers or cause subscription/write storms.

### 6. Separate browser storage

**Choice:** Standalone browser persistence uses an actual browser storage implementation behind target/feature gating. If unavailable, the hook/API returns or exposes an unsupported/error state and uses in-memory state without claiming persistence. Tauri frontends may use the Amethystate Tauri bridge separately.

**Rationale:** `amethystate-dioxus`'s reviewed WASM path assumes a Tauri backend. A local-storage function whose implementation ignores storage is misleading.

### 7. Do not shadow an external application's authority

**Choice:** Before persisting a candidate field, classify whether the current process is authoritative for it. A Tile or other attached frontend cannot persist canonical workspace/resource/buffer/view identities, action/keymap policy, focus/input/capture state, jobs/processes, protocol revisions, recovery state, or authorization merely because those facts are present in its render model. Such data continues to arrive from the owning daemon/service and mutations return as typed revision-fenced commands.

Only explicitly frontend-local preferences with a named owner, conflict policy, and reset behavior may use the Rats persistence adapter. A daemon-provided stable identity may be referenced only when the external contract permits a bounded preference association; the reference is not object persistence, lifecycle ownership, or recovery evidence.

**Rationale:** A second local database would create stale split-brain state and violate downstream dependency and recovery boundaries.

### 8. Keep sensitive data out by default

**Choice:** The initial schema excludes credentials, tokens, raw terminal output, unrestricted environment variables, and arbitrary process state. Every future sensitive field needs storage, redaction, export, and deletion policy.

**Rationale:** Convenience persistence must not silently become secret storage.

## Validation strategy

- Pure DTO-to-domain and domain-to-DTO round trips with generated live IDs supplied explicitly.
- Externally authoritative inventory tests that reject daemon/service snapshots and accept only declared frontend-local preference mappings without treating referenced external IDs as owned objects.
- Atomic rejection tests for duplicates, unknown versions, malformed values, and unsupported geometry.
- Store-level tests for clean initialization, migration chains, missing migration, future database version, drift, corruption, write failure, and flush.
- Subscription tests for external changes, same-source writes, duplicate values, dropped subscription scopes, and feedback suppression.
- Dependency searches proving no Amethystate/storage backend in Ratcore, reusable Meteorite crates, or reusable Subwayrat defaults.
- Browser tests proving local storage is actually read/written or unsupported status is visible.

## Risks / Trade-offs

- A macro-driven store can make schema behavior less obvious. Keep generated types behind adapter APIs and snapshot migration tests.
- Persisting showcase state can make deterministic demonstrations depend on prior runs. The pilot needs a temporary-store/test mode and a reset action.
- A frontend can mistake a complete daemon snapshot for locally durable state. Require authority classification and protocol refresh rather than convenient shadow persistence.
- Browser storage is synchronous, quota-limited, and user-clearable. Its adapter should remain small and must not promise desktop database semantics.
- Lazy writes improve responsiveness but complicate shutdown. The shell must expose and test an explicit flush/close path.