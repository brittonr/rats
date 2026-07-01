# Ratatui Integration Specification Delta

## Purpose

Clarifies the dependency boundary between reusable Subwayrat widget crates and Ratatui's modular crates so core widget libraries avoid backend feature leakage while app shells keep terminal lifecycle ownership.

## Requirements

### Requirement: Ratatui core dependency boundary
r[ratatui_integration.core_dependency_boundary] The system MUST classify Subwayrat crates that use Ratatui by dependency role and SHOULD depend on `ratatui-core` or `ratatui-widgets` instead of top-level `ratatui` whenever the crate only needs renderer-neutral widget traits, buffers, layout, style, text, symbols, or built-in widget implementations.

#### Scenario: Reusable crate uses the narrowest Ratatui dependency
r[ratatui_integration.core_dependency_boundary.scenario]
- GIVEN a reusable Subwayrat widget crate only renders to buffers and uses layout, style, text, or built-in widgets without terminal lifecycle or backend APIs
- WHEN its dependency boundary is audited and migrated
- THEN it uses the narrowest Ratatui crate that preserves behavior, keeps public APIs stable, and compiles in native and web-consumed validation profiles.

#### Scenario: Backend feature leakage is rejected
r[ratatui_integration.core_dependency_boundary.validation]
- GIVEN a reusable crate accidentally enables a terminal backend feature, reads terminal state, calls initialization helpers, or imports app-shell event APIs
- WHEN dependency-direction validation runs
- THEN the crate is reported as a backend leak unless it is explicitly classified as an app shell or backend adapter with supporting evidence.
