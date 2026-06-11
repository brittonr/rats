## Why

Meteorite uses CSS custom properties and Subwayrat uses ratatui `Style` values, but both need the same semantic theme decisions: colors, spacing, borders, radii, emphasis, states, and component variants. Without a shared typed source, theme names and token semantics drift between web and terminal renderers.

## What Changes

- Introduce a typed Nickel theme schema as the source of truth for Rats theme tokens.
- Export checked-in generated Rust data for ratatui styles and CSS custom properties for Meteorite.
- Add validation for missing tokens, invalid color values, duplicate variant names, and unsupported renderer mappings.
- Provide built-in theme presets and showcase previews for both frontends.

## Impact

- **Files**: `theme/*.ncl` or equivalent theme source, generated Rust/CSS artifacts, `met-core`, Subwayrat style modules, showcase previews.
- **Testing**: positive preset export tests and negative schema/renderer-mapping tests.
