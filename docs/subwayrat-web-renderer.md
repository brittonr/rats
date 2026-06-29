# Subwayrat Web Renderer Evidence

This document records the first shared evidence surface for the Ratzilla-backed Subwayrat web renderer change.

## Implemented contract

`ratcore::subwayrat_web_renderer` provides pure data contracts for:

- focused wasm/native/web check rows with pass, fail, and unsupported states;
- rendered widget and fixture identifiers;
- unsupported native-only paths with explicit reasons;
- deterministic BLAKE3 evidence hashes;
- a Ratzilla web showcase shell descriptor that does not require crossterm;
- backend-neutral widget profile diagnostics for ratatui default features and native crossterm opt-in;
- platform-neutral Ratzilla key and mouse input adapters that return shared action IDs or diagnostics.

## Evidence coverage

Positive tests cover:

- baseline evidence rows and deterministic evidence hashing;
- Ratzilla shell descriptors for browser-only showcase setup;
- Enter/mouse primary-button mappings to shared actions.

Negative tests cover:

- widget wasm blocker rows that name crossterm/default-feature causes;
- backend-neutral profile gaps;
- unsupported keys, unsupported modifier combinations, out-of-bounds mouse coordinates, and unknown mouse buttons.

## Boundary

The checked-in pure core intentionally avoids depending on browser APIs, Trunk, crossterm, or Ratzilla types. The future web shell can translate concrete Ratzilla events into these records at the application boundary.

## Validation

Focused ratcore validation passed with `./tools/check-workspace.sh ratcore`.
