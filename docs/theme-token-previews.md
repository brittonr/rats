# Theme token previews

Rats theme tokens are authored in `themes/rats-theme-tokens.ncl` and projected into checked-in runtime artifacts:

- Rust token data: `ratcore/src/generated_theme_tokens.rs`
- Meteorite CSS custom properties: `meteorite/crates/met-core/generated/theme-tokens.css`

Built-in presets currently cover:

- `rats-terminal-dark` for terminal-oriented dark UIs
- `rats-light` for light previews

Showcases should render representative widgets using semantic roles (`primary`, `surface`, `text`, `success`, `warning`, `error`) rather than hard-coded colors so Subwayrat and Meteorite previews demonstrate the same theme intent with renderer-appropriate styling.
