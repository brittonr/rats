## Why

The shared theme token direction is accepted, but generated theme artifacts can still drift unless freshness is a normal validation gate. Meteorite CSS custom properties, Subwayrat ratatui style data, and `ratcore` generated token modules should all prove they came from the same typed token source before maintainers review visual changes.

## What Changes

- Add a deterministic theme artifact freshness check for typed token source, generator metadata, and checked-in renderer artifacts.
- Use BLAKE3 content hashes or equivalent generated metadata to detect stale outputs before runtime.
- Add negative diagnostics for missing artifacts, unsupported generator versions, invalid renderer mappings, and stale generated files.
- Add fixture-backed theme preview matrices in TUI and Meteorite showcases for built-in themes and shared component states.

## Impact

- **Files**: theme token source, generated Rust/CSS artifacts, validation command or test helpers, showcase theme previews.
- **Testing**: positive freshness checks and negative stale/missing/unsupported artifact checks.
