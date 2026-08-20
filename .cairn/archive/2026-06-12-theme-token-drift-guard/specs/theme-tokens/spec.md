# Theme Tokens Specification Delta

## Purpose

Adds a deterministic drift guard and cross-renderer preview matrix for shared theme tokens.

## Requirements

### Requirement: Theme artifact drift guard
r[theme_tokens.drift_guard] The system MUST provide a deterministic freshness check that compares the typed theme token source, generator metadata, and checked-in renderer artifacts, failing before runtime when artifacts are missing, stale, invalid, or produced by an unsupported generator.

#### Scenario: Stale theme artifact fails validation
r[theme_tokens.drift_guard.scenario]
- GIVEN a renderer artifact was generated from an older theme token source
- WHEN theme token validation runs
- THEN validation fails with a deterministic diagnostic naming the stale artifact, renderer label, expected source identity, and actual artifact identity.

### Requirement: Theme preview matrix
r[theme_tokens.preview_matrix] The system SHOULD include fixture-backed TUI and Meteorite preview matrices for built-in themes and shared component states, including semantic colors, emphasis, variants, disabled state, focused state, and danger, warning, and success states.

#### Scenario: Preview demonstrates shared token semantics
r[theme_tokens.preview_matrix.scenario]
- GIVEN the built-in theme artifacts are fresh
- WHEN the TUI and Meteorite showcases render theme previews
- THEN each preview displays the same semantic state groups from shared fixtures while preserving renderer-owned visual presentation.
