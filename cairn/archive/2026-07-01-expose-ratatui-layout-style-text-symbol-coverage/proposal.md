## Why

Ratatui's current API includes layout helpers such as `Flex`, `Spacing`, `Offset`, row/column/position iterators, text helpers such as `Masked` and conversion traits, style shorthands through `Stylize`/`Styled`, palette/color parsing support, and a broad `symbols` module. The Rats workspace uses basic `Layout`, `Style`, `Line`, and `Span`, but does not document or showcase these newer primitive families.

These primitives are not always product features, but they shape how Subwayrat widgets should be authored and how examples teach users to compose terminal UIs. A dedicated coverage change can expose the useful primitives while keeping renderer-neutral logic in Ratcore when behavior is shared.

## What Changes

- Add coverage matrix rows and optional examples for Ratatui layout, style, text, and symbol primitives.
- Demonstrate `Flex`, `Spacing`, `Rows`, `Columns`, `Positions`, `Masked`, conversion traits, `Stylize`/`Styled`, color parsing/palette decisions, and symbol families where they improve showcase clarity.
- Identify primitive usage that belongs in Ratcore as pure layout/projection helpers versus renderer-owned Ratatui rendering code.
- Add positive and negative checks for impossible geometry, zero-sized areas, invalid color strings, masked text display, and missing symbol fallbacks.

## Impact

- **Files**: `docs/ratatui-coverage.md`, `subwayrat/crates/rat-showcase/*`, selected `rat-*` style/layout helper modules if examples become reusable, possible Ratcore pure geometry helpers, and this Cairn delta under `ratatui-integration`.
- **Testing**: pure layout/helper positive and negative tests where new helpers are added, showcase checks, docs evidence checks, and Cairn validation/gates when available.
