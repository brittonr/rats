## Why

Subwayrat can gain terminal polish quickly with TachyonFX, but long-term Rats should not treat terminal-cell effects as the canonical animation model. Meteorite needs equivalent motion and transition semantics through Dioxus state, CSS classes, CSS variables, and browser reduced-motion behavior.

This change defines the eventual parity path: shared animation intent and timing live in `ratcore`, while Subwayrat and Meteorite project that intent through renderer-owned adapters. That gives the project a roadmap for parity without forcing pixel-identical rendering or making either renderer depend on the other's animation technology.

## What Changes

- Define a renderer-neutral animation model for intent, timing, easing, playback policy, target scope, reduced-motion behavior, and deterministic diagnostics.
- Add renderer adapter contracts for Subwayrat/TachyonFX and Meteorite/Dioxus/CSS projections.
- Publish parity matrix rows for animation and effects so gaps are visible and actionable.
- Add replay/snapshot evidence that compares shared logical animation state across renderers using stable IDs and BLAKE3 hashes.
- Keep renderer-specific effect libraries behind adapters and out of `ratcore`.

## Impact

- **Files**: new or expanded `ratcore::animation` modules, Subwayrat animation adapter modules, Meteorite animation projection modules or components, renderer parity docs, replay/snapshot fixtures, workspace validation docs, and this Cairn delta.
- **Testing**: baseline and post-change `ratcore`, `rat-showcase`, `met-showcase`, `subwayrat-web`, and parity matrix checks; positive fixture coverage for matching logical animation state; negative fixture coverage for malformed timing, unsupported effects, reduced-motion fallback, and missing adapter support.
