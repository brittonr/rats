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

Machine-readable receipts are written by `tools/run-workbench-smoke.sh`:

The Cairn asks for this comparison as `cargo xtask check workbench`. This branch
has no `xtask` package (the foundation lane owns it), so the script is the
interim owner; the missing integration is reported rather than faked.

| Cell | Status | Receipt |
| --- | --- | --- |
| Model and cross-surface receipts | available | `cargo test -p rats-workbench -p rat-workbench -p iced-workbench -p met-workbench` |
| Subwayrat terminal TestBackend smoke | available | `subwayrat-tui-test-backend.receipt` |
| Subwayrat Linux PTY smoke | available when `script(1)` and a PTY exist | `subwayrat-tui-pty.receipt` |
| Iced X11 smoke | available when `xvfb-run` exists | `iced-workbench-x11.receipt` |
| Iced Wayland smoke | available when `WAYLAND_DISPLAY` is set | `iced-workbench-wayland.receipt` |
| Meteorite exact-Chromium runtime | missing: no browser harness in this change | none |
| Ratzilla exact-Chromium runtime and portal | missing: no browser harness in this change | none |
| Pixel 9 Pro Fold | missing: no Android SDK/NDK or device in this environment | none |
| Windows, macOS, iOS | missing by scope | none |

A missing cell is not inferred from another surface's receipt. Model receipts
prove identical behavior; they never satisfy a runtime, device, browser, or
host-portability grade.

## Time travel

The portal host owns one `Session`: an append-only log of accepted and rejected
inputs. Scrubbing replays `1..=N` from the initial model with pure `update` and
executes no effect. Input while scrubbed is rejected with a typed `Scrubbed`
diagnostic. Return-to-live replays the whole log; branch truncates the log at
the cursor; export writes the log as a canonical versioned fixture and import
replays it.
