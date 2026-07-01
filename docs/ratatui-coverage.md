# Ratatui coverage inventory

This inventory maps Ratatui API families to stable Rats workspace decisions. It is roadmap and validation evidence for `r[ratatui_integration.coverage_inventory]`: rows are valid only when the pure `ratcore::ratatui_integration::validate_ratatui_coverage` contract accepts them. Optional feature decisions are detailed in `docs/ratatui-feature-policy.md`, primitive authoring guidance is detailed in `docs/ratatui-primitives.md`, and terminal lifecycle/inline viewport decisions are detailed in `docs/ratatui-terminal-lifecycle.md`.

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
- Duplicate feature IDs, unknown statuses, complete rows without evidence, unsupported rows without reasons, and incomplete rows without next actions fail closed in `ratcore::ratatui_integration`.

| Feature ID | Ratatui API family | Workspace owner | Status | Ratcore / Meteorite relationship | Evidence | Unsupported / divergent reason | Next action |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `ratatui.buffer` | Buffer, Cell, and area drawing contracts | Subwayrat widget crates | pass-through | Ratcore keeps only renderer-neutral projections. | `subwayrat/crates/rat-widgets`; `docs/renderer-parity-matrix.md` |  | Keep buffer use renderer-owned and avoid moving buffers into Ratcore. |
| `ratatui.layout` | Rect, Layout, Constraint, Flex, Margin, Position, and Size | rat-showcase and Subwayrat widget crates | pass-through | Ratcore may own pure geometry helpers only when renderer-free. | `docs/ratatui-primitives.md`; `docs/renderer-parity-matrix.md`; `subwayrat/crates/rat-showcase/src/main.rs` |  | Keep primitive examples current before extracting new shared geometry helpers. |
| `ratatui.style-text-symbols` | Style, Color, Text, Line, Span, Masked, and symbol sets | rat-showcase and theme docs | pass-through | Theme token projection stays in Ratcore; Ratatui styling stays TUI-owned. | `docs/ratatui-primitives.md`; `docs/theme-token-previews.md`; `subwayrat/crates/rat-showcase/src/main.rs` |  | Keep primitive edge cases documented before adding shared helpers. |
| `ratatui.custom-widgets` | Widget and StatefulWidget implementations owned by Subwayrat | Subwayrat widget crates | wrapped | Compatibility render methods remain imperative shells. | `subwayrat/crates/rat-widgets`; `subwayrat/crates/rat-chrome` |  | Adopt reference-based widget impls where state ownership permits it. |
| `ratatui.builtin-widgets` | Charts, gauges, canvas, calendar, scrollbars, logo, mascot, and decorations | rat-showcase | needs-evidence | Built-ins stay pass-through unless Rats adds value-added state. |  |  | Add built-in showcase evidence and edge-state decisions. |
| `ratatui.terminal-lifecycle` | Terminal init, restore, draw loop, resize, and cleanup helpers | rat-showcase app shell | renderer-owned | Ratcore never owns terminal lifecycle or backend handles. | `docs/ratatui-terminal-lifecycle.md`; `subwayrat/crates/rat-showcase/src/terminal.rs`; `docs/rat-showcase-shell.md` |  | Preserve manual lifecycle until helper migration proves mouse capture, app tick timing, and cleanup behavior. |
| `ratatui.backends-crossterm` | Crossterm backend and event integration | app shells and backend adapters | renderer-owned | Subwayrat reusable crates should remain backend-free. | `subwayrat/crates/rat-showcase/Cargo.toml`; `docs/workspace-validation.md` |  | Keep backend feature ownership explicit in app shells and adapters. |
| `ratatui.ratzilla-web` | Ratzilla browser renderer and web input boundary | rat-ratzilla | renderer-owned | Meteorite owns the separate Dioxus web renderer. | `docs/subwayrat-web-renderer.md`; `docs/renderer-parity-matrix.md` |  | Keep web smoke evidence fresh as Ratzilla exposes more event classes. |
| `ratatui.macros` | Ratatui macros and optional convenience APIs | workspace policy | unsupported | No current Rats public API requires Ratatui macros. |  | No accepted workspace owner or validation evidence yet. | Approve macro use through a focused feature-policy change if a crate needs it. |
| `ratatui.feature-flags` | Optional backend, data, palette, performance, scrolling, and unstable features | workspace policy | needs-evidence | Feature use must name owner, reason, compatibility, and fallback. |  |  | Define feature policy rows and validation before adding new Ratatui features. |

## Positive and negative validation evidence

Positive coverage validates the checked-in baseline rows, sorted deterministic reports, and a complete `showcase-only` row with evidence.

Negative coverage rejects duplicate feature IDs, missing required fields, unknown statuses, complete rows without evidence, unsupported rows without reasons, and `needs-evidence` rows without next actions.

Focused command:

```bash
./tools/check-workspace.sh ratcore
```
