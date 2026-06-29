## Why

Subwayrat currently renders through ratatui/crossterm only. Shared logic such as `ratcore` and `rat-canvas` already checks for `wasm32-unknown-unknown`, but Subwayrat widget crates still pull ratatui's default crossterm backend and fail browser builds. This leaves no checked-in way to prove a Subwayrat widget can render in the browser.

Ratzilla provides a ratatui 0.30-compatible web backend with DOM, canvas, and WebGL2 renderers. Using it lets Subwayrat keep terminal-cell rendering semantics while adding a small web shell instead of inventing another browser backend.

## What Changes

- Split Subwayrat ratatui dependencies so reusable widget crates do not enable crossterm by default.
- Add a Ratzilla-backed web showcase crate or binary that renders selected Subwayrat widgets through `wasm32-unknown-unknown` and Trunk-compatible browser assets.
- Add platform-neutral input adapters that map Ratzilla key and mouse events into shared Subwayrat/Ratcore actions without depending on crossterm in wasm code.
- Publish validation evidence that distinguishes core wasm checks, web showcase checks, native showcase checks, and unsupported native-only paths.

## Impact

- **Files**: root and Subwayrat workspace manifests, selected `rat-*` crate manifests, a new web showcase package under `subwayrat/crates/`, Trunk `index.html` or equivalent assets, input adapter modules, validation docs/scripts, renderer parity evidence, and this Cairn spec delta.
- **Testing**: baseline wasm failure evidence, wasm `cargo check` for core and widget crates, web showcase build check, native `rat-showcase` smoke/check path, positive and negative adapter tests, and Cairn validation/gates.
