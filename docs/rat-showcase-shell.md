# Rat Showcase Shell Modularization Evidence

## Scope

The original drain slice introduced a deterministic `tab_shell` module for `rat-showcase`. The top-level binary still owns CLI parsing and drawing; `terminal` now owns guarded lifecycle and event-loop I/O, `application` owns normalized messages and transition metadata, and `tab_shell` owns tab identity, stable label ordering, focus counts, key-route diagnostics, safe invalid-tab handling, and export-contributor metadata.

## Tab contract

| Capability | Module owner | Evidence |
| --- | --- | --- |
| Tab identity and labels | `subwayrat/crates/rat-showcase/src/tab_shell.rs` | `TAB_REGISTRY`, `ShowcaseTab::label`, and `tab_labels()` preserve the existing label order. |
| Focus counts | `tab_shell` | `App::focusable_count` delegates to `tab_shell::focusable_count`; unit tests cover known and unknown tabs. |
| Key routing | `tab_shell` + `App` handlers | `tab_shell::key_route_for_index` returns deterministic route enums; `App::handle_tab_key` dispatches through that contract. |
| Invalid tab IDs | `tab_shell` | `valid_tab_index`, `key_route_for_index`, and `export_diagnostic` return safe no-op/diagnostic values. |
| Export participation | `tab_shell` | `export_contributors` records Parity, Terminal IDE, and Chrome as stable export contributors without changing generated Typst output. |

## Typed application shell

The follow-up application-runtime pilot adds these private seams without changing widget public APIs:

| Capability | Module owner | Evidence |
| --- | --- | --- |
| Normalized input/update | `application.rs` + `terminal/input.rs` | Crossterm key/mouse/resize events become typed messages before app update; pure tests require no terminal. |
| Explicit invalidation | `application.rs` + `terminal.rs` | Ignored input stays idle, resize/accepted input redraws, and animation deadlines start/stop with the visible animated tab. |
| Work ownership | `application/operation.rs` | Checked IDs, deterministic keyed replacement, typed completion/failure/cancellation/source closure, bounded FIFO pressure, and stable shutdown tests. |
| Terminal restoration | `terminal/guard.rs` | Recorder tests cover partial setup, ordered/idempotent cleanup, restoration failures, and panic unwind. |

`docs/application-runtime.md` records complete source-adoption, ownership, renderer-boundary, and validation evidence.

## Behavioral parity

| Surface | Baseline | Post-change | Result |
| --- | --- | --- | --- |
| CLI help | `cargo run -p rat-showcase -- --help > .pi/rat-showcase-help-before.txt` | `cargo run -p rat-showcase -- --help > .pi/rat-showcase-help-after.txt` | `cmp` produced no diff. |
| Typst export | `cargo run -p rat-showcase -- --export-typst .pi/rat-showcase-before.typ` | `cargo run -p rat-showcase -- --export-typst .pi/rat-showcase-after.typ` | `cmp` produced no diff. |
| Tab labels | Unit test `tab_labels_preserve_order` | Same test after refactor | Pass. |
| Action routing diagnostics | Unit tests for invalid tab ID, no-op routes, and missing export contributors | Same tests after refactor | Pass. |

## Validation commands

- `cargo fmt -p rat-showcase --check`
- `cargo test -p rat-showcase`
- `cargo check -p rat-showcase`
- `cargo run -p rat-showcase -- --help > .pi/rat-showcase-help-after.txt`
- `cargo run -p rat-showcase -- --export-typst .pi/rat-showcase-after.typ`
- `cmp .pi/rat-showcase-help-before.txt .pi/rat-showcase-help-after.txt`
- `cmp .pi/rat-showcase-before.typ .pi/rat-showcase-after.typ`

The workspace Octet wrapper was not used as evidence for this change because it is currently blocked by unrelated `rat-typst` stable ID drift documented in `docs/popup-overlay-migration.md` and `docs/workspace-validation.md`.
