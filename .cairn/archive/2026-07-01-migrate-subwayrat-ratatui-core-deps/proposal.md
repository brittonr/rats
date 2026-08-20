## Why

Ratatui now recommends custom widget libraries depend on `ratatui-core` when they only need widget traits, layout, style, text, and buffer contracts. Most reusable Subwayrat crates currently depend on the top-level `ratatui` crate, while app shells such as `rat-showcase` own terminal lifecycle and backend features.

Keeping all reusable crates on top-level `ratatui` makes dependency intent less clear and increases the risk that backend features leak into crates that should remain renderer-light and wasm-friendly. A focused dependency-boundary change can preserve public APIs while clarifying which crates need core traits versus app-owned terminal integration.

## What Changes

- Audit every `rat-*` crate that depends on top-level `ratatui` and classify whether it needs core traits/widgets only, built-in widget implementations, or full terminal/backend integration.
- Migrate reusable widget crates toward `ratatui-core` and/or `ratatui-widgets` where that preserves behavior and compile compatibility.
- Keep backend features such as `crossterm` owned by app shells or crates that explicitly normalize backend input.
- Add dependency-direction checks and focused compile tests that reject accidental backend feature leaks in reusable crates.

## Impact

- **Files**: selected `subwayrat/crates/rat-*/Cargo.toml`, imports in affected Subwayrat crates, Ratzilla/web validation docs, `docs/ratatui-coverage.md`, and this Cairn delta under `ratatui-integration`.
- **Testing**: baseline and post-change package checks for affected crates, wasm checks where reusable crates are consumed by Ratzilla, cargo tree/dependency-direction guards, negative feature-leak tests or scripts, and Cairn validation/gates when available.
