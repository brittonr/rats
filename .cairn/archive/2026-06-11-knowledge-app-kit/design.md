## Context

A knowledge kit should be a reusable composition layer over existing widgets and pure parsing/indexing helpers. It should not require a specific database, file format, or synchronization strategy.

## Decisions

### 1. Keep storage behind adapters

**Choice:** Define traits for documents, headings, tags, backlinks, agenda items, capture targets, and graph edges.

**Rationale:** Applications can use org files, markdown files, databases, or in-memory fixtures while the UI wiring remains reusable.

### 2. Use existing widgets as workflow panels

**Choice:** Compose `rat-outline`, `rat-capture`, `rat-tags`, `rat-backlinks`, `rat-agenda`, `rat-markdown`, `rat-fuzzy`, and graph/canvas crates.

**Rationale:** The kit should prove workflows and identify missing seams without duplicating widget logic.

### 3. Surface indexing errors explicitly

**Choice:** Invalid headings, backlinks, tags, date ranges, and capture targets produce deterministic diagnostics and safe fallback panels.

**Rationale:** Knowledge apps ingest messy user content; failure modes must be visible and non-destructive.

## Risks / Trade-offs

- The kit could become an application. Keep persistence, sync, and file watching out of scope unless supplied by adapters.
- Org and Markdown semantics differ. Start with adapter-level normalized concepts and renderer-specific previews.
