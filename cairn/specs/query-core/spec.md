# Query Core Specification

## Purpose

Defines the `query-core` capability.

## Requirements

### Requirement: Shared query model
r[query_core.model] The system MUST provide a renderer-neutral query model for predicates, compound filters, sort keys, grouping, facets, search terms, date ranges, and result metadata.

#### Scenario: Structured query captures common data-view operations
r[query_core.model.scenario]
- GIVEN a data view needs filtering, sorting, grouping, facets, or search highlights
- WHEN the view builds a structured query
- THEN the query model represents those operations without depending on ratatui, Dioxus, or a specific data crate.

### Requirement: Deterministic query evaluation
r[query_core.evaluation] The system MUST evaluate queries through pure schema-driven functions that return deterministic results, ordering, group keys, facet counts, and match metadata.

#### Scenario: Same data and query produce same results
r[query_core.evaluation.scenario]
- GIVEN a field schema, input records, and a valid query
- WHEN the query core evaluates the data
- THEN it returns stable matching records, ordering, grouping, facet counts, and match explanations for renderer consumption.

### Requirement: Query adapter surfaces
r[query_core.adapters] The system SHALL provide adapters for Rats data surfaces such as agenda items, tables, tags, backlinks, branches, fuzzy candidates, and command palette actions where those surfaces need shared query behavior.

#### Scenario: Multiple widgets share filter semantics
r[query_core.adapters.scenario]
- GIVEN two widgets expose equivalent field schemas over different data types
- WHEN they evaluate the same structured query through adapters
- THEN they apply the same predicate, sorting, grouping, and match metadata semantics.

### Requirement: Query error diagnostics
r[query_core.errors] The system MUST reject unknown fields, invalid ranges, unsupported operators, and type mismatches with deterministic diagnostics.

#### Scenario: Invalid query fails before rendering
r[query_core.errors.scenario]
- GIVEN a query references a field or operator that the data source schema does not support
- WHEN the query is validated or evaluated
- THEN the core reports deterministic errors and does not return partial renderer-specific results.
