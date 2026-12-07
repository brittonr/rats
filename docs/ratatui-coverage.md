# Ratatui coverage inventory

This inventory maps Ratatui API families to stable Rats workspace decisions. It is roadmap and validation evidence for `r[ratatui_integration.coverage_inventory]`: rows are valid only when the pure `rats_verify::ratatui_integration::validate_ratatui_coverage` contract accepts them. Optional feature decisions are detailed in `docs/ratatui-feature-policy.md`, primitive authoring guidance is detailed in `docs/ratatui-primitives.md`, and terminal lifecycle/inline viewport decisions are detailed in `docs/ratatui-terminal-lifecycle.md`.

Status vocabulary:

- `pass-through`: Rats uses the Ratatui API directly and does not wrap it today.
- `wrapped`: Subwayrat owns value-added widget behavior around Ratatui contracts.
- `showcase-only`: the API is demonstrated for discoverability but has no Rats wrapper.
- `renderer-owned`: terminal, browser, buffer, or framework behavior stays in renderer shells.
- `unsupported`: intentionally unavailable until a focused change approves it.
- `needs-evidence`: incomplete row that needs a next action before it can approve implementation.

Evidence rules:

- Complete rows (`pass-through`, `wrapped`, `showcase-only`, `renderer-owned`) cite at least one checked-in evidence path.
- `unsupported` rows name the reason and may cite evidence when useful.
- `needs-evidence` rows name the next action and are not implementation approval.
- Duplicate feature IDs, unknown statuses, complete rows without evidence, unsupported rows without reasons, and incomplete rows without next actions fail closed in `rats_verify::ratatui_integration`.

| Feature ID | Ratatui API family | Workspace owner | Status | Ratcore / Meteorite relationship | Evidence | Unsupported / divergent reason | Next action |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `ratatui.buffer` | Buffer, Cell, and area drawing contracts | Subwayrat widget crates | pass-through | Ratcore keeps only renderer-neutral projections. | `subwayrat/crates/rat-widgets`; `docs/renderer-parity-matrix.md` |  | Keep buffer use renderer-owned and avoid moving buffers into Ratcore. |
| `ratatui.layout` | Rect, Layout, Constraint, Flex, Margin, Position, and Size | rat-showcase and Subwayrat widget crates | pass-through | Ratcore may own pure geometry helpers only when renderer-free. | `docs/ratatui-primitives.md`; `docs/renderer-parity-matrix.md`; `subwayrat/crates/rat-showcase/src/main.rs` |  | Keep primitive examples current before extracting new shared geometry helpers. |
| `ratatui.style-text-symbols` | Style, Color, Text, Line, Span, Masked, and symbol sets | rat-showcase and theme docs | pass-through | Theme token projection stays in Ratcore; Ratatui styling stays TUI-owned. | `docs/ratatui-primitives.md`; `docs/theme-token-previews.md`; `subwayrat/crates/rat-showcase/src/main.rs` |  | Keep primitive edge cases documented before adding shared helpers. |
| `ratatui.custom-widgets` | Widget and StatefulWidget implementations owned by Subwayrat | Subwayrat widget crates | wrapped | Compatibility render methods remain imperative shells. | `subwayrat/crates/rat-widgets`; `subwayrat/crates/rat-chrome` |  | Adopt reference-based widget impls where state ownership permits it. |
| `ratatui.builtin-data-viz` | BarChart, Chart, and Sparkline built-ins | rat-showcase coverage matrix | showcase-only | Rats documents direct Ratatui use instead of duplicating charts. | `docs/ratatui-coverage.md` |  | Add domain chart wrappers only when shared data-view state is accepted. |
| `ratatui.builtin-canvas` | Canvas drawing, shapes, and map helpers | rat-showcase coverage matrix | showcase-only | Ratcore may own pure drawing intent only through a future change. | `docs/ratatui-coverage.md` |  | Keep canvas demos pass-through until a renderer-neutral drawing model is accepted. |
| `ratatui.builtin-calendar` | calendar::Monthly date display | rat-showcase coverage matrix | showcase-only | rat-datepicker remains the value-added interactive calendar. | `docs/ratatui-coverage.md`; `subwayrat/crates/rat-showcase/src/main.rs` |  | Keep Subwayrat datepicker behavior separate from direct Monthly demos. |
| `ratatui.builtin-decoration` | Block, Clear, Fill, borders, and decoration primitives | rat-showcase and Subwayrat widget crates | pass-through | rat-chrome owns value-added chrome; simple decoration stays direct. | `docs/ratatui-coverage.md`; `subwayrat/crates/rat-showcase/src/main.rs` |  | Keep decoration direct unless a chrome wrapper adds shared behavior. |
| `ratatui.builtin-progress-scroll` | Gauge, LineGauge, Scrollbar, and Sparkline progress indicators | rat-showcase coverage matrix | showcase-only | rat-widgets owns value-added progress and loader components. | `docs/ratatui-coverage.md` |  | Wrap only when shared progress or scroll state exceeds direct Ratatui behavior. |
| `ratatui.builtin-collections` | List, Table, Tabs, and comparison collection widgets | rat-showcase and Subwayrat widget crates | pass-through | rat-table, rat-tree, and tab shell own app-specific behavior. | `docs/ratatui-coverage.md`; `subwayrat/crates/rat-showcase/src/main.rs` |  | Keep direct built-ins as comparison points beside value-added Subwayrat widgets. |
| `ratatui.builtin-branding` | RatatuiLogo and RatatuiMascot branding widgets | rat-showcase coverage matrix | showcase-only | Branding remains showcase/demo content, not Ratcore state. | `docs/ratatui-coverage.md` |  | Use branding widgets for demos only; do not make them product dependencies. |
| `ratatui.terminal-lifecycle` | Terminal init, restore, draw loop, resize, and cleanup helpers | rat-showcase app shell | renderer-owned | Ratcore never owns terminal lifecycle or backend handles. | `docs/ratatui-terminal-lifecycle.md`; `subwayrat/crates/rat-showcase/src/terminal.rs`; `docs/rat-showcase-shell.md` |  | Preserve manual lifecycle until helper migration proves mouse capture, app tick timing, and cleanup behavior. |
| `ratatui.backends-crossterm` | Crossterm backend and event integration | app shells and backend adapters | renderer-owned | Subwayrat reusable crates should remain backend-free. | `subwayrat/crates/rat-showcase/Cargo.toml`; `docs/workspace-validation.md` |  | Keep backend feature ownership explicit in app shells and adapters. |
| `ratatui.ratzilla-web` | Ratzilla browser renderer and web input boundary | rat-ratzilla | renderer-owned | Meteorite owns the separate Dioxus web renderer. | `docs/subwayrat-web-renderer.md`; `docs/renderer-parity-matrix.md` |  | Keep web smoke evidence fresh as Ratzilla exposes more event classes. |
| `ratatui.effects-tachyonfx` | Terminal-cell effects after Ratatui rendering | rat-showcase app shell | renderer-owned | Ratcore owns only shared animation intent; Meteorite projects shared IDs through CSS/Dioxus instead of TachyonFX. | `docs/animation-parity.md`; `subwayrat/crates/rat-showcase/src/effects.rs`; `cargo tree -e features -i tachyonfx -p rat-showcase` | Terminal effects are renderer-owned and must not leak into `ratcore`, Meteorite crates, or reusable widget defaults. | Keep TachyonFX scoped to app shells/adapters; open a parity change before moving animation semantics into shared core. |
| `ratatui.macros` | Ratatui macros and optional convenience APIs | workspace policy | unsupported | No current Rats public API requires Ratatui macros. |  | No accepted workspace owner or validation evidence yet. | Approve macro use through a focused feature-policy change if a crate needs it. |
| `ratatui.feature-flags` | Optional backend, data, palette, performance, scrolling, and unstable features | workspace policy | needs-evidence | Feature use must name owner, reason, compatibility, and fallback. |  |  | Define feature policy rows and validation before adding new Ratatui features. |

## Positive and negative validation evidence

Positive coverage validates the checked-in baseline rows, sorted deterministic reports, complete built-in widget family rows with evidence, and a complete `showcase-only` row with evidence.

Negative coverage rejects duplicate feature IDs, missing required fields, unknown statuses, complete rows without evidence, unsupported rows without reasons, and `needs-evidence` rows without next actions. Built-in edge cases are represented as deterministic matrix decisions: empty or invalid data visualization inputs fall back to documented direct Ratatui handling, tiny areas remain renderer-owned, unsupported branding/product use is kept showcase-only, and missing evidence fails closed in Ratcore validation.

Focused command:

```bash
./tools/check-workspace.sh ratcore
```
