## Phase 1: Theme schema

- [x] [serial] r[theme_tokens.schema] Define a Nickel contract for shared Rats theme tokens and built-in presets.
- [x] [serial] r[theme_tokens.validation] Add validation fixtures for missing required tokens, invalid colors, duplicate names, and unsupported mappings.
- [x] [parallel] r[theme_tokens.schema.scenario] Add positive checks for light, dark, and terminal-oriented presets.
- [x] [parallel] r[theme_tokens.validation.scenario] Add negative checks for malformed Nickel theme inputs.

## Phase 2: Renderer exports

- [x] [serial] r[theme_tokens.exports] Generate checked-in ratatui style data and Meteorite CSS custom property artifacts.
- [x] [parallel] r[theme_tokens.exports.scenario] Add positive tests proving both renderer exports preserve semantic role names and variant aliases.
- [x] [parallel] r[theme_tokens.validation.scenario] Add negative tests for stale generated outputs and unsupported renderer token projections.

## Phase 3: Showcase previews

- [x] [serial] r[theme_tokens.showcase] Add side-by-side TUI and Meteorite theme previews.
- [x] [serial] r[theme_tokens.showcase.scenario] Document how applications add custom themes through the Nickel schema and export step.

## Drain Resolution

Resolved by approving `themes/rats-theme-tokens.ncl` as the Nickel source, `ratcore/src/generated_theme_tokens.rs` as checked-in Rust data, `meteorite/crates/met-core/generated/theme-tokens.css` as checked-in CSS, and `ratcore::theme_tokens` as the freshness/validation check.
