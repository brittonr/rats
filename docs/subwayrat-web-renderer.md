# Subwayrat Web Renderer Evidence

This document records the shared and renderer-owned evidence surface for the Ratzilla-backed Subwayrat web renderer change.

## Implemented contract

`ratcore::subwayrat_web_renderer` provides pure data contracts for:

- focused wasm/native/web check rows with pass, fail, and unsupported states;
- rendered widget and fixture identifiers;
- unsupported native-only paths with explicit reasons;
- deterministic BLAKE3 evidence hashes;
- a Ratzilla web showcase shell descriptor that does not require crossterm;
- backend-neutral widget profile diagnostics for ratatui default features and native crossterm opt-in;
- platform-neutral Ratzilla key and mouse input adapters that return shared action IDs or diagnostics.

`subwayrat/crates/rat-ratzilla` provides the renderer-owned shell. It keeps browser setup in the package boundary, supplies `index.html`/`Trunk.toml` assets for Trunk, initializes a Ratzilla `DomBackend` on `wasm32`, renders selected Subwayrat ratatui widgets, and maps concrete Ratzilla key/mouse events into the Ratcore adapter outcomes.

## Evidence coverage

Positive tests cover:

- baseline evidence rows and deterministic evidence hashing;
- Ratzilla shell descriptors for browser-only showcase setup;
- Enter/mouse primary-button mappings to shared actions;
- `rat-ratzilla` evidence rows naming rendered fixture IDs and unsupported native-only paths;
- native `TestBackend` smoke rendering for the Ratzilla showcase frame.

Negative tests cover:

- widget wasm blocker rows that name crossterm/default-feature causes;
- backend-neutral profile gaps;
- unsupported keys, unsupported modifier combinations, out-of-bounds mouse coordinates, and unknown mouse buttons.

## Boundary

The checked-in Ratcore pure core intentionally avoids depending on browser APIs, Trunk, crossterm, or Ratzilla types. The `rat-ratzilla` shell translates concrete Ratzilla events into those records at the application boundary. Reusable Subwayrat widget crates depend on `ratatui` with default backend features disabled; native shells opt into the crossterm backend explicitly.

Unsupported native-only paths remain visible:

- `rat-showcase.native.raw-mode`: requires crossterm terminal process I/O.
- `rat-nodegraph.examples.interactive`: owns a native crossterm event loop.

## Validation

Focused validation evidence:

- Baseline before dependency split: `nix develop ./meteorite -c cargo check --target wasm32-unknown-unknown -p ratcore -p rat-canvas -p rat-widgets` failed in `crossterm`.
- Post-change wasm check: `nix develop ./meteorite -c cargo check --target wasm32-unknown-unknown -p ratcore -p rat-canvas -p rat-widgets -p rat-ratzilla` passed.
- Native Ratzilla shell tests: `nix develop ./ratcore -c cargo test -p rat-ratzilla` passed.
- Native Subwayrat shell check: `./tools/check-workspace.sh rat-showcase` passed.
- Focused ratcore validation passed earlier with `./tools/check-workspace.sh ratcore`.
