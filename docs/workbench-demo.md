# Workbench multi-surface demo

`rats-workbench` is the demonstration application for the Rats claim that one
renderer-neutral model drives terminal, native, and browser surfaces. It owns
`AppModel`, `AppMessage`, `update`, `subscriptions`, projections, the canonical
binding and command catalogs, the deterministic dataset, and the fixture.

Shells own only their platform vocabulary:

| Surface | Package | Owns |
| --- | --- | --- |
| Subwayrat terminal | `rat-workbench` | Crossterm normalization, terminal lifecycle, Ratatui painting |
| Subwayrat Ratzilla | `rat-workbench/web` | DOM backend, cell geometry, Ratzilla input, redraw |
| Iced desktop | `iced-workbench` | Iced events, window measurement, tasks, painting |
| Iced Android | `iced-workbench-mobile` | Android event loop, wgpu surface, touch and keyboard normalization |
| Meteorite DOM | `met-workbench` | Dioxus events, DOM structure, portal time-travel controls |
| Portal embedded pane | `rat-workbench/web::mount_external` | Terminal construction only; reads the host projection cell |

No shell owns a second model, a row filter, a binding table, or an effect
decision. The shared fixture in `rats_workbench::fixture` is dispatched through
each shell's normalized adapter and compared byte for byte against
`reference_receipt()`.

## Committed channels

The Workbench composes Core 10 families without moving them: command palette,
tree, virtualized table, docking, and dialog come from `ratcore`; the query
filter uses `ratcore::query`; theme switching consumes
`ratcore::generated_theme_tokens` and `ratcore::theme_tokens`; tree flattening
uses `ratcore::tree`; the table window uses `ratcore::viewport`; dock geometry
uses `ratcore::docking`. Shortcut labels are derived from the single binding
table in `rats_workbench::bindings`.

## Evidence

`cargo xtask check workbench` runs the model package and each shell package.
Every shell test compares its receipt through
`rats_workbench::compare_receipts`, which names the surface, step, and field of
the first difference instead of failing anonymously.

Runtime receipts are written by `tools/run-workbench-smoke.sh`:

| Cell | Status | Evidence or exact blocker |
| --- | --- | --- |
| Model and cross-surface receipts | pass | `cargo xtask check workbench`; four byte-identical receipts |
| Subwayrat terminal TestBackend smoke | pass | `subwayrat-tui-test-backend.receipt` |
| Subwayrat Linux PTY smoke | pass | `subwayrat-tui-pty.receipt` via `script(1)` |
| Iced Linux X11 smoke | blocked | winit cannot open `libX11.so.6` in this environment |
| Iced Linux Wayland smoke | blocked | winit reports `WaylandError(Connection(NoWaylandLib))` |
| Meteorite exact-Chromium runtime | blocked | no `dx`-built `met-workbench` bundle and no exact-Chromium scenario harness |
| Ratzilla exact-Chromium runtime | blocked | no `dx`-built `rat-workbench` bundle and no exact-Chromium scenario harness |
| Portal exact-Chromium keyboard/tree test | blocked | no portal browser bundle or harness; the host test covers dispatch and both projections only |
| Pixel 9 Pro Fold Android run | blocked | `adb devices` lists no device and `ANDROID_HOME`, `ANDROID_NDK_HOME`, `JAVA_HOME` are unset |
| Windows, macOS, iOS | missing | out of scope for this change |

A missing cell is not inferred from another surface's receipt. Model receipts
prove identical behavior; they never satisfy a runtime, device, browser, or
host-portability grade.

The checked summary is `docs/generated/workbench/runtime-status.tsv`. It records
the receipt hashes for the two available runtime runs and the exact blocker for
each blocked cell.

## Split-screen portal

`met-workbench` owns one `PortalHost`, and therefore one `Session` and one
`AppModel`. The DOM pane renders `WorkbenchView` projections; the embedded
Ratzilla pane is mounted with `rat_workbench::web::mount_external` over a
projection cell and an input callback, so it stores no model of its own.
`normalize_key` turns a DOM keyboard event into a `SurfaceInput`, one dispatch
appends exactly one log entry, and both panes read the same updated projection.
The host test `keyboard_tree_selection_appears_in_both_panes` proves that
selection flow without a browser.

## Time travel

The portal host owns one `Session`: an append-only log of accepted and rejected
inputs. Scrubbing replays `1..=N` from the initial model with pure `update` and
executes no effect. Input while scrubbed is rejected with a typed `Scrubbed`
diagnostic. Return-to-live replays the whole log; branch truncates the log at
the cursor; export writes the log as a canonical versioned fixture and import
replays it.
