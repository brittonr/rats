# Reusable host-effect isolation

Reusable Rats behavior now exchanges bounded plain data with an application shell. It does not choose or acquire clipboard, terminal, filesystem, persistence, or clock mechanisms. The contracts do not assert that any native or browser mechanism works; mechanism support requires exact target-scoped runtime evidence.

Accepted requirements are in `.cairn/specs/reusable-host-effects/spec.md`; completed proposal/design/tasks are archived at `.cairn/archive/1970-01-01-isolate-reusable-host-effects/`.

## Typed request and later-message contracts

r[reusable_host_effects.contracts]

Each migrated feature has its own contract rather than a universal `Host`/`Platform` trait:

| Feature | Reusable input/output | Final owner |
| --- | --- | --- |
| Selection | `ClipboardRequest` and `ClipboardOutcomeMessage` | Application clipboard/privacy adapter |
| Terminal image | `ProtocolEnvironmentSnapshot`, prepared finite bytes, writer capability/readiness, exact writer outcome | Application terminal adapter and supplied writer |
| Completion | `CompletionQuery`, `CompletionSnapshot`, candidates retaining opaque IDs | Canonical resource/path adapter |
| Diff | `DiffContentSnapshot` and `DiffView`/`DiffDiagnostic` | Content/encoding/freshness adapter |
| History | `CommandHistorySnapshot` and typed load/save outcomes | Named application persistence adapter |
| Notifications/toasts | caller-supplied `NotificationMoment` or monotonic milliseconds | Application clock and scheduler |

Requests contain no callbacks, host handles, executors, backend events, or resource objects. Generation/request identity is checked when later outcomes return. Unsupported, denied, stale, malformed, failed, and capacity-pressure results are content-free and do not overwrite accepted component state.

r[reusable_host_effects.contracts.scenario]

Focused tests submit current and stale clipboard messages, current and rejected history messages, current and stale completion snapshots, and current/error diff facts. Adapters return data; none can mutate component state directly.

## Clipboard intent

r[reusable_host_effects.clipboard]

`rat-selection` now validates finite generation-bound grapheme/display-cell snapshots and performs exact linear or rectangular extraction; the ambiguous display-cell-to-byte path was removed. `SelectionExtraction::clipboard_request` delegates to `ClipboardRequest::try_new`, which emits at most 65,536 UTF-8 bytes with caller-owned request identity, snapshot generation, and cause. See `docs/text-selection-cell-model.md`. Empty text is `Ok(None)` rather than false success. Debug output reports only byte count.

The old `copy_to_clipboard` function and its `base64` dependency were removed. No reusable/default code reads `WAYLAND_DISPLAY`, launches `wl-copy`, writes OSC 52, writes stdout, or chooses a fallback. There is currently no maintained Rats clipboard executor; applications must attach current capability, privacy policy, authorization, and a mechanism-specific adapter.

r[reusable_host_effects.clipboard.scenario]

Tests cover accepted/current classification, unsupported and denied vocabularies, stale results, empty selection, capacity pressure, and content-free diagnostics. Process-failed and writer-failed are explicit diagnostic classes. Since no mechanism executor remains, missing commands or writers cannot cause a partial/fallback effect in this reusable path.

## Terminal-image acquisition

r[reusable_host_effects.terminal_image]

`rat-image` still performs finite checked admission and produces complete prepared protocol bytes before any external write. Protocol detection now consumes `ProtocolEnvironmentSnapshot`; the shell may construct that snapshot from native, browser, test, or policy facts. The crate does not read process environment.

`write_prepared_terminal_image` remains the named supplied-writer edge and preserves exact complete/zero/partial byte outcomes. `TerminalImageWriterCapability` is evaluated before writing and distinguishes ready, unsupported, and denied. `/dev/tty`, implicit writer selection, controlling-terminal acquisition, `detect_protocol()` with no input, `write_prepared_to_controlling_terminal`, and `render_image_to_terminal` were removed from the reusable surface.

r[reusable_host_effects.terminal_image.scenario]

Native tests preserve all finite preparation and failing-writer behavior. Static source checks reject `/dev/tty`, environment reads, stdout, or target fallback from default source. Portable WASM checking covers the reusable library. An exact `x86_64-pc-windows-msvc` `rat-image` check builds `std` and the library from source; this is compile evidence only. No Windows or terminal runtime support is claimed.

## Supplied filesystem/resource facts

r[reusable_host_effects.filesystem]

`rat-widgets` no longer parses paths or reads directories. `project_path_completions` filters one generation-bound snapshot using explicit case and result-limit policy. Every entry supplies its own match, display, and insertion strings, container fact, eligibility, and opaque `CompletionEntryId`. Reusable code does not append `/` or `\\`, inspect `Path`/`OsString`, change current directory, or infer existence.

`rat-diff` no longer reads a label as a path. `DiffView::from_snapshot` and `DiffView::from_contents` consume supplied content. Snapshot states distinguish present, missing, deleted, denied, decode-failed, read-failed, and stale. Result kinds distinguish unchanged, new, modified, and deleted. Labels and aggregate content have explicit byte bounds.

r[reusable_host_effects.filesystem.scenario]

Completion tests preserve caller-supplied Unix, Windows, browser-virtual, and remote insertion syntax; cover sensitive/insensitive matching, deterministic ordering and limits, stale/denied/failed snapshots, unrepresentable entries, and equal display labels with distinct opaque identities. Diff tests distinguish all supplied states without converting a denied/decode/read failure into deletion. Neither test mutates process current directory.

## Command-history persistence

r[reusable_host_effects.history]

`rat-widgets` defaults are now empty. The `persistence` feature, `serde_json` dependency, `load_json`, and `save_json` were removed. `CommandHistory` remains bounded and in-memory. `storage_snapshot` exports versioned plain data; a named application adapter owns codec choice, path/location, directory creation, reads/writes/flush, retention, privacy, export/delete, atomicity, and diagnostics.

`apply_load_outcome` accepts only the current base generation, a supported version, bounded non-empty entries, and no consecutive duplicates. Missing, denied, malformed, future-version, read-failed, stale, excessive, and invalid outcomes preserve accepted state. Save-denied/write-failed/flush-failed outcomes are separately typed. This does not add command history to the application-persistence pilot schema.

r[reusable_host_effects.history.scenario]

Tests cover missing, denied, malformed, future, stale, duplicate, excessive, read/write/flush failure, current load, and explicit empty reset. Rejection tests compare the complete prior history value before and after.

## Explicit observed time

r[reusable_host_effects.time]

Terminal notifications use `NotificationMoment`, a caller-owned monotonic millisecond coordinate. Constructors require `*_at`; expiry requires `is_expired_at`. Ambient `info`/`warning`/`error`, `is_expired`, and `Instant::now` convenience calls were removed. `rat-showcase`, as the native application shell, owns an `Instant` epoch and converts observations to `NotificationMoment`.

Meteorite toast data similarly evaluates expiry against supplied monotonic milliseconds. `met-overlay` no longer spawns a timer, and searchable-select no longer spawns a target-conditional delayed task. Application render loops/schedulers decide when to remove toasts or close controls.

r[reusable_host_effects.time.scenario]

Pure expiry tests use identical numeric observations and include pre-creation, before-boundary, and exact-boundary values. Reusable-source checks reject ambient monotonic/wall-time calls, browser globals, timezone/environment reads, schedulers, and target-conditioned timer paths.

## Defaults and named adapters

r[reusable_host_effects.defaults]

| Package/profile | Default status | Host edge |
| --- | --- | --- |
| `rat-selection` | data-only | none; shell executes clipboard intent |
| `rat-image` | finite preparation plus caller-supplied writer function | no acquisition or implicit writer |
| `rat-widgets` | `default = []` | no path/history/time acquisition |
| `rat-diff` | supplied content only | no file reads |
| `met-overlay`, `met-widgets` | no timer/executor dependency | application schedules observations |
| `rat-inline` | explicitly classified backend adapter | native terminal geometry/output |

The compatibility migration is intentionally source-breaking where an old convenience function could not report truthful outcomes. No empty compatibility feature restores old behavior. Cargo metadata checks reject default persistence and direct `base64`, `serde_json`, `tempfile`, or `gloo-timers` dependencies in the affected packages.

r[reusable_host_effects.defaults.scenario]

Validation inspects default/no-default metadata and checks native and WASM portable profiles independently. Enabling another native adapter cannot replace these canonical data-only transitions because there is no feature-gated alternate implementation.

## Application and downstream authority

r[reusable_host_effects.authority]

A Rats request is not authorization. Before execution, the current application owner must attach canonical identity, generation/revision, capabilities, privacy/retention policy, and authorization. The effect owner validates again and returns a fresh typed outcome/snapshot. Rats does not resolve a path/resource from display text, infer capability from an OS/environment label, repair external state, shadow-persist history, or retry a partial terminal write.

Equal path labels, insertion strings, request integers, and generations remain values in different authority domains. `CompletionEntryId` is opaque and caller-scoped; diff labels are display-only. Downstream applications remain canonical writers and final validators under `docs/downstream-application-authority.md`.

r[reusable_host_effects.authority.scenario]

Seeds cover equal display labels with distinct opaque IDs, stale generations, missing/denied capabilities, denied resource snapshots, and supplied failed outcomes. None grants a read, write, repair, persistence, process, or terminal effect.

## Compatibility and verification

r[reusable_host_effects.verification]

Focused command:

```bash
./tools/check-workspace.sh reusable-host-effects
```

It runs package formatting/tests, pure negative seeds, native and WASM checks, default/dependency/source boundaries, the terminal-image and host-portability rails, and documentation/authority checks. Direct boundary command:

```bash
nix develop ./ratcore -c bash tools/check-reusable-host-effects.sh
```

Closeout results:

- `./tools/check-workspace.sh reusable-host-effects` passed affected formatting; 12 `rat-selection`, 20 `rat-image`, 156 `rat-widgets`, 14 `rat-diff`, 13 `rat-inline` unit tests and 5 inline integration tests; focused 4-toast and 17-searchable-select tests; `rat-showcase` compilation; strict no-dependency Clippy for the pure touched Subwayrat packages; default/no-default checks; reusable and Meteorite WASM checks; exact Windows `rat-image` compilation; and all source/dependency/portability/terminal-image/authority rails.
- Full Ratcore passed 458 unit, 11 integration, 6 documentation, and 9 compile-fail documentation tests. Full `met-overlay` passed 10 tests. Full `met-widgets` repeated its baseline result: 146 tests passed and the unrelated pre-existing `workspace_shell::diagnostics_and_disabled_actions_remain_visible` assertion failed.
- `./tools/check-workspace.sh subwayrat-web` passed WASM type/link, native smoke, Trunk bundle, Chromium render, and Enter/Escape/pointer interaction smoke. Metadata, hygiene, and the maintained `all` aggregate passed.
- Strict `rat-image` Clippy passed through the terminal-image rail, and strict no-dependency Clippy passed for `rat-selection`, `rat-widgets`, and `rat-diff`. Broader strict checks remain blocked by pre-existing `rat-inline`, Meteorite, and dependency diagnostics; no lint level or exception was changed.
- The official quality gate remained fail-closed on 1,634 unique workspace Octet IDs. Its current run observed 39 unique IDs in affected source paths (only the source paths reached by that run); no baseline ID or lint policy was changed.
- Cairn proposal/design/21-task gates and strict validation passed; the accepted specification was synced and the change archived.

r[reusable_host_effects.verification.scenario]

Compilation and deterministic tests establish only the checked data contracts. They do not prove clipboard, OSC 52, `wl-copy`, `/dev/tty`, native path syntax, browser storage, terminal image display, timer scheduling, Windows/macOS behavior, or downstream integration. There is no direct runtime mechanism evidence in this change; those support cells remain missing or partial under the host-portability evidence policy.
