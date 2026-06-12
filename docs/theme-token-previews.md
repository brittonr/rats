# Theme token previews

Rats theme tokens are authored in `themes/rats-theme-tokens.ncl` and projected into checked-in runtime artifacts. Runtime crates consume generated Rust/CSS data and do not evaluate Nickel.

- Rust token data: `ratcore/src/generated/theme/tokens.rs`
- Meteorite CSS custom properties: generated from the same semantic presets
- Subwayrat ratatui style data: generated from the same semantic presets
- Generated snapshot page: `docs/generated/components/theme-tokens.md`
- BLAKE3 manifest rows: `docs/generated/snapshot-manifest.md`

Built-in presets currently cover:

- `rats-terminal-dark` for terminal-oriented dark UIs
- `rats-light` for light previews

## Drift guard

Theme validation compares three deterministic inputs before runtime:

1. the typed source bytes and BLAKE3 source identity;
2. generator metadata (`rats-theme-token-generator-v1`);
3. checked-in renderer artifacts for `ratatui-rust` and `meteorite-css`.

Validation fails for missing artifacts, stale artifact content, stale source identity, unsupported generator versions, invalid colors, duplicate variants, and unsupported renderer mappings.

## Preview matrix

Showcases should render fixture-backed rows for semantic colors, emphasis, variants, disabled state, focused state, and danger/warning/success states. Subwayrat and Meteorite may present those rows differently, but both should use the same semantic roles (`primary`, `surface`, `text`, `success`, `warning`, `error`) rather than hard-coded colors.
