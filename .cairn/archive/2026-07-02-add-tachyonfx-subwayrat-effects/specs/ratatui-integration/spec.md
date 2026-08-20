# Ratatui Integration Specification Delta

## Purpose

Adds a scoped dependency policy for terminal-only animation effects so TachyonFX can be evaluated in Subwayrat without blocking future Meteorite parity or leaking terminal buffer semantics into shared core crates.

## Requirements

### Requirement: Ratatui effects dependency boundary
r[ratatui_integration.effects_dependency_boundary] The system MUST keep terminal buffer effect libraries such as TachyonFX scoped to app shells, showcase code, or renderer-owned Subwayrat adapters unless a separate cross-renderer Cairn approves shared animation semantics.

#### Scenario: Terminal effect dependency is scoped
r[ratatui_integration.effects_dependency_boundary.scenario]
- GIVEN Subwayrat wants terminal-cell effects and Meteorite needs DOM/CSS animation semantics
- WHEN TachyonFX is added to the workspace
- THEN the dependency is owned by `rat-showcase` or a Subwayrat renderer adapter, while `ratcore`, Meteorite crates, and default reusable widget crates remain free of TachyonFX requirements.

#### Scenario: Effect dependency leak fails safely
r[ratatui_integration.effects_dependency_boundary.validation]
- GIVEN `ratcore`, a Meteorite crate, or a default reusable Subwayrat widget crate starts depending on TachyonFX without an approved parity Cairn
- WHEN dependency-direction validation or review runs
- THEN the dependency is reported as a renderer-boundary leak with a deterministic next action to move the usage into a renderer adapter or open a parity change.

### Requirement: Ratatui effects feature policy
r[ratatui_integration.effects_feature_policy] The system SHOULD declare TachyonFX with explicit features and SHOULD keep default features disabled unless the selected owner records why default features, runtime effect strings, or DSL parsing are required.

#### Scenario: Effect feature set is explicit
r[ratatui_integration.effects_feature_policy.scenario]
- GIVEN a Subwayrat app shell or adapter needs TachyonFX for native terminal effects
- WHEN the dependency is declared
- THEN the manifest names the selected TachyonFX features, avoids unreviewed default feature expansion, and records whether the DSL feature is unsupported, deferred, or explicitly accepted.

#### Scenario: Unsupported effect feature fails safely
r[ratatui_integration.effects_feature_policy.validation]
- GIVEN a runtime effect string, disabled DSL path, unsupported effect family, zero-sized render area, or missing terminal-effect support is requested
- WHEN the effect adapter evaluates the request
- THEN it produces a deterministic no-op, fallback, or diagnostic instead of panicking, mutating shared state, or requiring Meteorite to mimic terminal-cell semantics.
