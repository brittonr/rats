# Rat Showcase Shell Modularization Evidence

## Scope

This drain slice introduces a deterministic `tab_shell` module for `rat-showcase`. The top-level binary still owns CLI parsing, terminal lifecycle, drawing, and event-loop I/O, while `tab_shell` owns tab identity, stable label ordering, focus counts, key-route diagnostics, safe invalid-tab handling, and export-contributor metadata.

## Tab contract

| Capability | Module owner | Evidence |
| --- | --- | --- |
| Tab identity and labels | `subwayrat/crates/rat-showcase/src/tab_shell.rs` | `TAB_REGISTRY`, `ShowcaseTab::label`, and `tab_labels()` preserve the existing label order. |
| Focus counts | `tab_shell` | `App::focusable_count` delegates to `tab_shell::focusable_count`; unit tests cover known and unknown tabs. |
| Key routing | `tab_shell` + `App` handlers | `tab_shell::key_route_for_index` returns deterministic route enums; `App::handle_tab_key` dispatches through that contract. |
| Invalid tab IDs | `tab_shell` | `valid_tab_index`, `key_route_for_index`, and `export_diagnostic` return safe no-op/diagnostic values. |
| Export participation | `tab_shell` | `export_contributors` records Parity, Terminal IDE, and Chrome as stable export contributors without changing generated Typst output. |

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
