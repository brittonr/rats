# Ratatui dependency boundary

This audit is evidence for `r[ratatui_integration.core_dependency_boundary]`. It keeps reusable Subwayrat crates on the narrowest Ratatui dependency that preserves public behavior, while app shells keep terminal lifecycle and backend features.

## Classification vocabulary

- `core-only`: uses layout, buffer, style, text, symbols, or geometry contracts only; prefer `ratatui-core`.
- `widgets-only`: uses Ratatui built-in widgets without terminal lifecycle; prefer `ratatui-widgets` once imports are isolated.
- `full-ratatui`: depends on top-level `ratatui` re-exports or broad widget APIs until a focused slice narrows it.
- `backend-adapter`: owns terminal events, image protocols, or backend integration explicitly.
- `app-shell`: owns terminal lifecycle, backend features, and operator-facing runtime behavior.

## Current decisions

| Crate family | Classification | Dependency decision | Evidence | Next action |
| --- | --- | --- | --- | --- |
| `rat-scrolltile` | core-only | Migrated from top-level `ratatui` to `ratatui-core` because it only imports `layout::Rect` for pure layout results. | `subwayrat/crates/rat-scrolltile/Cargo.toml`; `subwayrat/crates/rat-scrolltile/src/layout.rs`; `nix develop ./ratcore -c cargo test -p rat-scrolltile` | Keep future layout-only crates on `ratatui-core`. |
| `rat-showcase` | app-shell | Keeps top-level `ratatui` with `crossterm` because it owns terminal lifecycle, app drawing, input dispatch, and validation export. | `subwayrat/crates/rat-showcase/Cargo.toml`; `docs/ratatui-terminal-lifecycle.md` | Do not migrate while it owns backend behavior. |
| `rat-keymap` | backend-adapter | Keeps top-level `ratatui` with `crossterm` because it normalizes key events from the app shell boundary. | `subwayrat/crates/rat-keymap/Cargo.toml`; key parser tests | Revisit only if key event types move to a narrower crate. |
| reusable widget crates using only `Frame`, `Buffer`, `layout`, `style`, `text`, or built-in widgets | full-ratatui | Stay on top-level `ratatui` until each crate has a focused import migration and package check. | `subwayrat/crates/rat-widgets`; `rat-chrome`; `rat-table`; `rat-tree`; `rat-spreadsheet` | Migrate one crate slice at a time after baseline tests pass. |
| `rat-inline` | backend-adapter | Keeps top-level `ratatui` plus `crossterm` because inline rendering owns terminal growth and commit behavior. | `docs/ratatui-terminal-lifecycle.md`; `subwayrat/crates/rat-inline/Cargo.toml` | Keep terminal growth evidence separate from reusable widget migrations. |

## Positive and negative validation evidence

Positive evidence: `rat-scrolltile` compiles and tests through `ratatui-core` with the same public layout result types and no top-level `ratatui` dependency.

Negative evidence: app shells and backend adapters are explicitly retained on top-level `ratatui`/`crossterm`; moving them to `ratatui-core` would hide terminal lifecycle ownership and is rejected by this audit until a narrower backend contract exists.

Focused commands:

```bash
nix develop ./ratcore -c cargo test -p rat-scrolltile
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh rat-showcase
./tools/check-workspace.sh subwayrat-web
./tools/check-workspace.sh quality
```
