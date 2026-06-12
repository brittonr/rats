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
