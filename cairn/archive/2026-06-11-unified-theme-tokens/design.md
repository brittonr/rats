## Context

Themes are configuration, so the default authoring language should be Nickel with contracts. Runtime crates should consume checked-in generated artifacts rather than executing Nickel during application startup.

## Decisions

### 1. Author theme tokens in Nickel

**Choice:** Define a Nickel contract for palettes, semantic roles, spacing, border, typography-ish terminal emphasis, component states, and variant aliases.

**Rationale:** Nickel gives schema checking, defaults, and merge semantics while keeping theme data reviewable.

### 2. Generate renderer-specific artifacts

**Choice:** Export generated Rust constants for ratatui consumers and CSS custom property strings for Meteorite consumers.

**Rationale:** Runtime crates stay simple and deterministic. Renderer-specific details remain projections of the same semantic theme source.

### 3. Validate projections with fixtures

**Choice:** Keep positive fixtures for valid presets and negative fixtures for missing or unsupported mappings.

**Rationale:** Theme breakage is often visual, but schema and projection failures can be caught before visual review.

## Risks / Trade-offs

- Generated artifacts add a freshness requirement. Add a small check that fails when Nickel source and generated outputs drift.
- Some terminal styles cannot represent web-specific tokens. Mappings should be explicit and may mark unsupported tokens as intentionally ignored.
