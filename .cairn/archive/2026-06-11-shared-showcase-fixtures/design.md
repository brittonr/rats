## Context

A component library needs examples that are both human-friendly and regression-friendly. The fixture source should describe the example intent and data, while each renderer owns how to display it.

## Decisions

### 1. Define fixtures as renderer-neutral component scenarios

**Choice:** A fixture describes component family, example ID, title, props/data, state labels, interactions, and expected renderer capabilities.

**Rationale:** The same fixture can drive a TUI panel, a web card, visual snapshot generation, and docs tables.

### 2. Track renderer support explicitly

**Choice:** Fixtures may declare supported renderers and known unsupported capabilities with reasons.

**Rationale:** Not every component maps perfectly between terminal and web. Explicit support metadata avoids pretending all examples are cross-renderer.

### 3. Generate stable fixture data

**Choice:** Use typed source plus generated Rust modules instead of ad hoc JSON parsing at runtime.

**Rationale:** Showcase startup stays simple and invalid fixtures fail during checks.

## Risks / Trade-offs

- Shared fixtures can become lowest-common-denominator examples. Allow renderer-specific sections while keeping the shared core comparable.
- Fixture schemas need versioning once external users rely on them.
