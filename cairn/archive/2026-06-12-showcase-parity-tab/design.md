## Context

`ratcore::showcase_fixtures` validates parity baseline rows, and snapshot docs can gate evidence. The next slice should expose that baseline in the UI without moving renderer-specific presentation into `ratcore`.

## Decisions

### 1. Add a shared parity summary core

**Choice:** Add pure helpers that build representative fixture rows and convert them into deterministic display summaries.

**Rationale:** Both showcases can render the same facts while keeping terminal and web markup separate.

### 2. Make the TUI surface a read-only tab

**Choice:** Add a `Parity` tab to `rat-showcase` that renders a table-like read-only paragraph with fixture status, docs targets, and evidence.

**Rationale:** The first visible slice does not need interaction. Read-only output is enough to prove discoverability and parity data flow.

### 3. Make the Meteorite surface a section

**Choice:** Add a `Fixture Parity` section to `met-showcase` using existing cards/badges/layout primitives.

**Rationale:** `met-showcase` is a scrolling component page rather than a tabbed app, so a section matches its current shell.

## Risks / Trade-offs

- A handpicked sample baseline could drift from full docs. Mitigation: build it through the same validation types and include negative tests for stale/invalid rows.
- The TUI table can become cramped. Mitigation: keep concise status labels and put details in docs targets/evidence text.
