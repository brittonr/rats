## Context

The spreadsheet crate currently keeps its core behavior close to the widget: `Grid`, `CellAddr`, `CellRange`, `CellValue`, formula evaluation, `CursorState`, `ScrollState`, `Selection`, `EditState`, and `handle_action` already exist. Rendering draws column headers, row numbers, selected ranges, and inline cell editors, but the UI does not yet expose a spreadsheet-level chrome layer around the grid.

This change should add that chrome without turning the renderer into the source of truth. The pure core should derive displayable chrome state from `SpreadsheetState` inputs, and the imperative shell should only handle ratatui drawing and input routing.

## Decisions

### 1. Add a renderer-neutral chrome projection first

**Choice:** Define pure projection helpers for active target labels, raw formula/value text, edit mode labels, status summaries, header affordances, and diagnostics before adding ratatui drawing.

**Rationale:** The projection can be tested with plain grid/state inputs and reused by future renderer adapters. This keeps formula bar, status bar, and header behavior out of terminal buffer code.

### 2. Keep the formula bar on the existing edit/commit path

**Choice:** Formula bar edits must use the same validation, parse, commit, undo, and dependent recalculation behavior as inline cell editing.

**Rationale:** A second mutation path would risk inconsistent formula caches, validator bypasses, or different undo semantics. The formula bar is another input shell, not a separate data model.

### 3. Treat selection summary as deterministic derived data

**Choice:** The status bar summary should derive from the selected range or active cell and report counts and numeric aggregates without mutating grid state.

**Rationale:** Aggregates are cheap, observable feedback. Keeping them derived avoids stale summary state and makes edge cases such as empty selections and formula errors easy to test.

### 4. Model header interactions as intents

**Choice:** Row/column header clicks, resize drags, and context menu actions should produce typed intents before applying any grid mutation.

**Rationale:** Header operations are visible and potentially destructive. Intent projection makes whole-row/column selection, resize clamping, insert/delete/clear/freeze commands, and invalid targets deterministic before renderer shells wire them to actions.

### 5. Defer larger spreadsheet features to follow-up Cairns

**Choice:** Sheet tabs, fill handles, filter dropdowns, find/replace, and formatting palettes are not part of this first tranche unless they are needed to keep API seams coherent.

**Rationale:** Formula/name bar, selection status, and header affordances use existing state and provide high value with bounded scope. The larger surfaces each deserve separate behavior and validation packages.

## Risks / Trade-offs

- A formula bar can duplicate inline editor behavior if shared edit helpers are not extracted first. Keep shared commit logic explicit and covered by tests.
- Status summaries over large selections may become expensive later. Start with deterministic simple aggregation and leave virtualization/caching as a future optimization.
- Header command menus can imply mutations that are not implemented yet. This change may expose typed command intents first and wire destructive mutations only when their behavior is specified and tested.
- Tiny terminal viewports may not have room for all chrome. Projection and layout helpers must degrade by hiding or truncating chrome before drawing over grid cells.
