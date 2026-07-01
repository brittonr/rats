# Ratatui Integration Specification Delta

## Purpose

Adds coverage decisions and examples for Ratatui layout, style, text, and symbol primitives so Subwayrat authors can use current Ratatui capabilities without unnecessary wrappers or renderer-bound shared logic.

## Requirements

### Requirement: Ratatui primitive coverage
r[ratatui_integration.primitive_coverage] The system SHOULD classify and demonstrate useful Ratatui primitive families for layout, style, text, and symbols, and MUST keep any shared Rats behavior derived from those primitives as pure explicit-input projection or geometry helpers rather than Ratatui buffer or terminal code.

#### Scenario: Primitive examples guide widget authors
r[ratatui_integration.primitive_coverage.scenario]
- GIVEN Ratatui primitives for flexible layout, spacing, row and column iteration, positions, masked text, text conversion, style shorthands, color or palette decisions, and symbol families
- WHEN coverage docs or showcase examples are rendered
- THEN they show deterministic authoring patterns and identify whether each primitive is pass-through, showcased, a shared-helper candidate, unsupported, or needs further evidence.

#### Scenario: Primitive edge cases fail safely
r[ratatui_integration.primitive_coverage.validation]
- GIVEN zero-sized areas, impossible geometry, invalid color strings, empty or masked text, missing symbols, or unsupported primitive features
- WHEN primitive coverage examples or shared helpers are evaluated
- THEN they clamp, no-op, fallback, or report deterministic diagnostics without panicking or introducing Ratatui buffer dependencies into Ratcore.
