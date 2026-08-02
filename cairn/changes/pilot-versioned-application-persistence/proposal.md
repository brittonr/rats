## Why

Rats has durable identifiers, docking preset serialization, optional widget JSON persistence, and a `met-hooks::use_local_storage` API whose current implementation does not read or write browser storage. These paths do not form one versioned application persistence boundary. Schema evolution, migration failure, external changes, write feedback, corrupt data, and future-version data are handled inconsistently or not at all.

Amethystate offers persistent-only state for Ratatui/TEA shells, Dioxus 0.7 integration for native/Tauri use, explicit versions and migrations, drift reports, source-aware subscriptions, and structured tracing. It is a promising dependency, but it must remain an app-owned persistence adapter rather than becoming authoritative domain state or a dependency of Ratcore and reusable component crates. Its standalone WASM story is Tauri-oriented and does not replace real browser `localStorage` support.

## What Changes

- Define a versioned application persistence boundary that separates pure domain state, renderer-local state, and durable DTOs.
- Inventory theme, keybinding, docking, workspace-layout, command-history, and preference data as durable, transient, sensitive, externally authoritative, or unsupported.
- Pilot pinned Amethystate integration in a native app-shell/private adapter with explicit backend features and no default dependency leakage into reusable crates.
- Map loads, external changes, migration/drift reports, save completion, and failures into typed application messages and diagnostics.
- Add explicit durable snapshot mappings that regenerate live session IDs and exclude terminal/process handles, focus captures, diagnostics, animation progress, renderer caches, and state canonically owned by an attached daemon or other external application service.
- Implement or truthfully fail a standalone browser-storage adapter instead of presenting the current placeholder as persistence.
- Add migration, corruption, future-version, drift, feedback-loop, shutdown-flush, and dependency-boundary evidence.

## Out of Scope

- Moving Amethystate, Serde storage I/O, file watchers, or async execution into Ratcore.
- Making persistence mandatory for `meteorite`, `met-widgets`, or reusable `rat-*` widget defaults.
- Persisting secrets, credentials, PTY handles, process IDs, active pointer capture, live-only IDs, or diagnostic history without a separate security decision.
- Cross-device synchronization, collaborative state, cloud storage, or distributed conflict resolution.
- Shadow-persisting Tile or another downstream service's canonical workspace, resource/buffer/view, action/keymap, focus/input/capture, process/job, revision, recovery, or authorization state from a Rats frontend.
- Treating a mounted Ratzilla surface as a persistence backend.

## Impact

- **Files**: a private/app-shell persistence adapter or feature, durable DTO and mapping tests, `rat-showcase` pilot wiring, `met-hooks` browser-storage behavior, workspace/docking/theme/keybinding documentation, and a new accepted application-persistence specification.
- **Dependencies**: pinned Amethystate packages only in the private/native adapter; standalone browser storage uses a browser-owned API behind its own target/feature boundary.
- **Coordination**: this pilot follows semantic identifiers, the typed application-runtime contract, and typed docking identities so durable DTOs and storage messages consume accepted identity, ratio, and effect boundaries. The docking change owns layout/preset DTO conversion; this change owns app-shell storage and versioned application snapshots. A downstream frontend may persist only explicitly frontend-local preferences; daemon/service snapshots remain externally authoritative and enter through their existing protocol.
- **Testing**: clean install, round trip, v1-to-v2 migration, missing migration, future version, drift, malformed/corrupt data, external update, echo suppression, write/flush failure, dependency-tree checks, native/wasm focused checks, and Cairn gates.
- **Source reviewed**: Amethystate revision `9cabc9cb03a77e2de973351cf2bb454ea6d62dd4` (`v0.9.3`, MIT), including the Dioxus adapter and retain-mode guidance.