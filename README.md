# rats

Combined workspace for the related Rust UI crates:

- `ratcore/` — pure shared logic
- `subwayrat/` — ratatui widget crates under `subwayrat/crates/rat-*`
- `meteorite/` — Dioxus component crates under `meteorite/crates/met-*`

The root `Cargo.toml` is the unified Cargo workspace entrypoint. The old per-project workspace files remain in place for local compatibility.

## Useful commands

```bash
cargo metadata --locked --no-deps --format-version 1
cargo check -p ratcore -p rat-fuzzy -p met-command-palette
cargo test -p met-command-palette
```

Showcase packages were renamed to avoid duplicate package names in one workspace:

- `subwayrat/crates/rat-showcase` (`rat-showcase`)
- `meteorite/crates/met-showcase` (`met-showcase`)
