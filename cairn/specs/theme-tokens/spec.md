# Theme Tokens Specification

## Purpose

Defines the `theme-tokens` capability.

## Requirements

### Requirement: Typed theme token source
r[theme_tokens.schema] The system MUST define shared Rats theme tokens with a typed Nickel contract covering semantic colors, emphasis, spacing, borders, component states, variants, and renderer mapping metadata.

#### Scenario: Preset themes satisfy the contract
r[theme_tokens.schema.scenario]
- GIVEN a built-in light, dark, or terminal-oriented theme preset
- WHEN the Nickel theme contract is evaluated
- THEN the preset validates with all required semantic roles and renderer mapping metadata present.

### Requirement: Renderer theme exports
r[theme_tokens.exports] The system SHALL export checked-in generated artifacts for ratatui style consumers and Meteorite CSS custom property consumers from the same theme token source.

#### Scenario: One theme source generates terminal and web artifacts
r[theme_tokens.exports.scenario]
- GIVEN a valid shared theme source
- WHEN the export step runs
- THEN it produces ratatui-compatible Rust data and Meteorite-compatible CSS custom properties that preserve semantic token names, variants, and state mappings.

### Requirement: Theme validation failures
r[theme_tokens.validation] The system MUST reject missing tokens, invalid color values, duplicate variant names, stale generated artifacts, and unsupported renderer mappings with deterministic diagnostics.

#### Scenario: Invalid theme fails before runtime
r[theme_tokens.validation.scenario]
- GIVEN a theme source with malformed colors, missing semantic roles, or renderer mappings that cannot be represented
- WHEN validation or export runs
- THEN the command reports deterministic issue details and does not update generated artifacts.

### Requirement: Theme showcase previews
r[theme_tokens.showcase] The system SHOULD include TUI and Meteorite showcase previews for built-in themes and custom theme examples.

#### Scenario: Showcase proves cross-renderer theme parity
r[theme_tokens.showcase.scenario]
- GIVEN a built-in or custom theme has generated artifacts
- WHEN showcase previews render representative widgets in both frontends
- THEN the previews demonstrate the same semantic roles and component states using renderer-appropriate styling.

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
