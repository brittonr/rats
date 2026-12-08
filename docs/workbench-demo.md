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

The cross-surface proof is a checked `rats-sim` replay fixture at
`docs/generated/workbench/cross-surface.rats-sim`. It records every encoded
input plus the BLAKE3 initial and per-step observation hashes. The terminal,
Iced, Meteorite DOM, and portal adapters each replay the same fixture through
their own dispatch and painted-row projection; `rats-workbench-conformance`
requires one identical trace and names the surface and first differing step.
Regenerate the fixture only with the ignored
`write_checked_fixture` test in that package.

## Committed channels

The Workbench composes Core 10 families without moving them: command palette,
tree, virtualized table, docking, and dialog come from `ratcore`; the query
filter uses `ratcore::query`; theme switching consumes
`ratcore::generated_theme_tokens` and `ratcore::theme_tokens`; tree flattening
uses `ratcore::tree`; the table window uses `ratcore::viewport`; dock geometry
uses `ratcore::docking`. Shortcut labels are derived from the single binding
table in `rats_workbench::bindings`.

## Evidence

`cargo xtask check workbench` runs the model package and each shell package,
including `rats-workbench-conformance`, compiles `met-workbench` for
`wasm32-unknown-unknown`, and reports the Android shell as blocked when no
SDK/NDK is present. Every shell test compares its
receipt through `rats_workbench::compare_receipts`, which names the surface,
step, and field of the first difference instead of failing anonymously. The
portal host also compares `Session::receipt()` with the model reference.

Runtime receipts are written by `tools/run-workbench-smoke.sh`:

| Cell | Status | Evidence or exact blocker |
| --- | --- | --- |
| Model and cross-surface receipts | pass | `cargo xtask check workbench`; model, three shell, and portal receipts are byte-identical |
| Meteorite wasm32 compile | pass | `cargo check -p met-workbench --target wasm32-unknown-unknown` |
| Portal host projection and receipt | pass | `cargo test -p met-workbench`; one host cell changes on dispatch, scrub, return, branch, and import |
| Mobile shared update path | pass | `cargo test -p iced-workbench app::tests::platform_events_reach_the_one_model` |
| Subwayrat terminal TestBackend smoke | pass | `subwayrat-tui-test-backend.receipt` |
| Subwayrat Linux PTY smoke | pass | `subwayrat-tui-pty.receipt` via `script(1)` |
| Iced Linux X11 smoke | pass | `iced-workbench-x11.receipt` under `Xvfb :99`; host Nix X11 libraries on `LD_LIBRARY_PATH` |
| Iced Linux Wayland smoke | blocked | winit reports `WaylandError(Connection(NoWaylandLib))`; the X11 Xvfb cell is the recorded Linux run |
| Mobile Android shell | blocked | no adb device and unset `ANDROID_NDK_HOME`, `ANDROID_NDK_ROOT`, `ANDROID_HOME`; `cargo check --target aarch64-linux-android` fails on the missing `aarch64-linux-android-clang`; only the shared Iced update path is host-tested |
| Meteorite exact-Chromium runtime | pass | `target/workbench-evidence/met-workbench-exact-chromium.receipt` sha256=`96d53c57…074559` from `./tools/check-workbench-browser.sh`; Dioxus 0.7.10 bundle in Chromium 149.0.7827.53 over CDP, one DOM dispatch, one host model, one embedded grid, `backend_size=93x28` with 2604 grid cells |
| Ratzilla exact-Chromium runtime | pass | `target/workbench-evidence/rat-workbench-exact-chromium.receipt` sha256=`73fad70f…816b5b` from `./tools/check-workbench-browser.sh`; Trunk 0.21.14 + wasm-bindgen 0.2.121 bundle in Chromium 149.0.7827.53 over CDP, exactly one dispatch, one grid, `surface=rat-workbench`, `binding=standalone` |
| Portal exact-Chromium keyboard/tree test | pass | `target/workbench-evidence/portal-exact-chromium-keyboard-tree.receipt` sha256=`7d00e8f4…5375346`; keyboard tree selection in the embedded Ratzilla pane and the DOM pane agree after three dispatches for three events, with a rejected forged second-model negative and `backend_size=93x28` locked to 2604 grid cells |
| Pixel 9 Pro Fold Android run | blocked | `adb devices` lists no device and `ANDROID_HOME`, `ANDROID_NDK_HOME`, `JAVA_HOME` are unset |
| Windows, macOS, iOS | missing | out of scope for this change |

A missing cell is not inferred from another surface's receipt. Model receipts
prove identical behavior; they never satisfy a runtime, device, browser, or
host-portability grade.

The checked summary is `docs/generated/workbench/runtime-status.tsv`. It records
the receipt hashes for the available runtime runs, the exact blocker for each
blocked cell, and the next action for each missing cell.

`cargo xtask check workbench` admits that table through
`rats_verify::workbench_evidence`. A runtime cell is `pass` only with a direct
runtime receipt for the exact surface and its `sha256` digest. A model, replay,
compile, or host-test receipt never supports a runtime cell: when one is the
only receipt offered, the cell is `missing` with the exact mounted run it still
needs, even if the model receipt itself passes. `blocked` names a runtime
attempt or prerequisite that failed, and `missing` always names a next action.
The conformance package fails the check by cell if a model receipt is promoted
to surface support.

## Split-screen portal

`met-workbench` owns one `PortalHost`, and therefore one `Session` and one
`AppModel`. `PortalHost` also owns the projection cell that the embedded pane
reads, and refreshes it after every dispatch, scrub, return-to-live, branch, and
import, so the embedded pane cannot show a stale revision that the DOM pane has
already left. The DOM pane renders `WorkbenchView` projections; the embedded
Ratzilla pane is mounted with `rat_workbench::web::mount_external` over that
cell and an input callback, so it stores no model of its own. `normalize_key`
turns a DOM keyboard event into a `SurfaceInput`, one dispatch appends exactly
one log entry, and both panes read the same updated projection. The host tests
`keyboard_tree_selection_appears_in_both_panes`,
`pane_projection_follows_every_host_mutation`, and
`portal_receipt_matches_the_model_reference` prove that flow without a browser.

## Time travel

The portal host owns one `Session`: an append-only log of accepted and rejected
inputs. Scrubbing replays `1..=N` from the initial model with pure `update` and
executes no effect. Input while scrubbed is rejected with a typed `Scrubbed`
diagnostic. Return-to-live replays the whole log; branch truncates the log at
the cursor. Export writes the log as a `rats-sim` replay fixture through
`rats_sim::replay::ReplayFixture`; import parses that fixture, replays it, and
rejects subject, initial, step, or trace-hash drift before adopting the new
session.
