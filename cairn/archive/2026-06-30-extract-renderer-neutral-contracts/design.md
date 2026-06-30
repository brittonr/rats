## Context

`ratcore` is the shared pure-logic crate. The repository already uses it for action registries, docking, focus, pointer routing, queries, theme tokens, tree flattening, viewport logic, terminal IDE models, and renderer parity evidence. Future modularity work should continue that pattern only when the behavior is truly renderer-neutral.

## Decisions

### 1. Use the parity matrix as the candidate inventory

**Choice:** Extend renderer parity evidence with shared-core candidate rows that identify the feature family, current renderer owners, proposed ratcore owner, extraction status, evidence, and next action.

**Rationale:** Parity rows already describe gaps and ownership. Adding extraction status prevents invisible duplication and records why a feature is shared, renderer-owned, or intentionally divergent.

### 2. Require a strict `ratcore` acceptance gate

**Choice:** Move a contract into `ratcore` only when it can be expressed as pure deterministic data and functions with stable diagnostics and without renderer/I/O dependencies.

**Rationale:** `ratcore` should not become a dumping ground for convenience wrappers around ratatui, Dioxus, DOM, terminal, filesystem, or process APIs.

### 3. Keep adapters thin and renderer-owned

**Choice:** Renderer crates translate between ratatui/Dioxus/backend events and shared models, but `ratcore` owns only renderer-neutral state, actions, validation, and projection helpers.

**Rationale:** This preserves composability and makes pure logic testable without standing up either renderer.

### 4. Pair extraction with negative tests

**Choice:** Every extracted shared contract gets positive tests for valid behavior and negative tests for malformed data, duplicate IDs, unsupported operations, empty collections, boundary geometry, or missing adapters as appropriate.

**Rationale:** Safe failure is part of the shared contract and prevents each renderer from inventing divergent error behavior.

## Risks / Trade-offs

- Some duplicated renderer code may be cheaper to leave in place if the abstraction would leak renderer details. The inventory should allow an explicit renderer-owned decision.
- A shared contract can slow iteration if it is extracted before both renderers understand the behavior. Keep candidates as candidates until acceptance criteria are met.
- Parity evidence must distinguish incomplete shared-core extraction from complete renderer support.
