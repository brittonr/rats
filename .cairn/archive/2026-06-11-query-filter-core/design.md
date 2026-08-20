## Context

Rats has many data-presenting widgets. Query behavior should be independent of presentation, while each data source controls its field schema and value extraction.

## Decisions

### 1. Keep query evaluation schema-driven

**Choice:** Define a query AST plus field schema traits so data sources decide which fields, types, and operators are valid.

**Rationale:** The core stays generic without knowing agenda items, tags, rows, backlinks, or command descriptors.

### 2. Separate parsing from evaluation

**Choice:** Support structured query construction first, with optional text parsing as a separate layer.

**Rationale:** UI controls can build typed queries directly, and text query syntax can evolve without contaminating evaluator logic.

### 3. Preserve match explanations

**Choice:** Query results can carry matched fields, score/order metadata, group keys, and facet counts.

**Rationale:** Renderers need highlights and summaries, but those should be deterministic outputs of the query core.

## Risks / Trade-offs

- A query DSL can grow too large. Start with common predicates, sorting, grouping, facets, and search terms.
- Field extraction traits may need object-safe and generic variants for different data sources.
