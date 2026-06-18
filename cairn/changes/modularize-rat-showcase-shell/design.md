## Context

The showcase binary is a release-facing integration harness for many Subwayrat and shared `ratcore` capabilities. It also carries CLI behavior and generated Typst export behavior that are validated by tests. The modularization should reduce coupling without changing user-visible behavior.

## Decisions

### 1. Extract tab modules behind a small contract

**Choice:** Define a tab-facing contract for tab identity, state construction, action handling, render assembly, help text, and export participation.

**Rationale:** Each tab can own its local behavior while the app shell keeps a uniform route for selection, key dispatch, and evidence export.

### 2. Keep core decisions pure where possible

**Choice:** Move tab selection, action routing, keybinding lookup, and export ordering into deterministic helpers that take plain inputs and return outputs.

**Rationale:** These helpers can be tested without terminal setup. The imperative shell remains responsible only for CLI, terminal I/O, event polling, and process exits.

### 3. Preserve behavior before improving UX

**Choice:** Capture baseline help/export/tab-list behavior first, then refactor with parity tests before adding new features.

**Rationale:** This is a maintainability slice. Any product changes should be separate Cairn packages so regressions are easy to isolate.

### 4. Avoid a big-bang rewrite

**Choice:** Extract coherent groups incrementally: app model, routing/keymap, export, fixture/parity tabs, then remaining demo tabs.

**Rationale:** A staged approach keeps diffs reviewable and lets each extraction run focused tests.

## Risks / Trade-offs

- Temporary module boundaries may be imperfect while extraction is underway. Prefer a boring, stable seam over premature abstractions.
- Moving export code can reorder generated output accidentally. Tests should assert stable headings, fixture IDs, and output snippets before and after extraction.
