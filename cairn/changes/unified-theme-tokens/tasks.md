## Phase 1: Theme schema

- [ ] [serial] r[theme_tokens.schema] Define a Nickel contract for shared Rats theme tokens and built-in presets.
- [ ] [serial] r[theme_tokens.validation] Add validation fixtures for missing required tokens, invalid colors, duplicate names, and unsupported mappings.
- [ ] [parallel] r[theme_tokens.schema.scenario] Add positive checks for light, dark, and terminal-oriented presets.
- [ ] [parallel] r[theme_tokens.validation.scenario] Add negative checks for malformed Nickel theme inputs.

## Phase 2: Renderer exports

- [ ] [serial] r[theme_tokens.exports] Generate checked-in ratatui style data and Meteorite CSS custom property artifacts.
- [ ] [parallel] r[theme_tokens.exports.scenario] Add positive tests proving both renderer exports preserve semantic role names and variant aliases.
- [ ] [parallel] r[theme_tokens.validation.scenario] Add negative tests for stale generated outputs and unsupported renderer token projections.

## Phase 3: Showcase previews

- [ ] [serial] r[theme_tokens.showcase] Add side-by-side TUI and Meteorite theme previews.
- [ ] [serial] r[theme_tokens.showcase.scenario] Document how applications add custom themes through the Nickel schema and export step.
