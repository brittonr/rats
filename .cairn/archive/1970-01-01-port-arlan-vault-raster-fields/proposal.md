## Why

Eighteen Vault studies are primarily bounded raster, tile, stamp, ASCII,
particle, or sampled-image algorithms. They are the best first implementation
batch because their useful state transitions can be deterministic Rust without
requiring a shared GPU abstraction. Today they exist only as reference
TypeScript and cannot be exercised through Rats fixtures, Ratatui buffers, or
Meteorite's Rust/WASM shell.

## What Changes

- Port the 18 catalogued raster-field entries to bounded Rust models and
  effect-specific projections.
- Add pure reducers driven by supplied viewport facts, elapsed time, pointer
  samples, seeds, and prepared resource facts; remove `Math.random`,
  `performance.now`, global events, and implicit device state from shared logic.
- Add Subwayrat Ratatui adapters with explicit cell quantization and honest
  approximation/unsupported statuses.
- Add Meteorite Dioxus/Canvas adapters in Rust/WASM for visuals needing physical
  pixels; browser lifecycle and frame scheduling remain in Meteorite.
- Add static/reduced-motion fallbacks, keyboard alternatives for meaningful
  interactions, deterministic fixtures, and renderer-specific snapshots.
- Preserve attribution and do not vendor the referenced images, audio, sprite
  sheets, fonts, cutout manifests, or other media without separate provenance.

## Entry Set

`pixel-brushes`, `datamosh`, `dot-cut`, `folder-embroidery`, `badge-trail`,
`text-reveal`, `lego-reveal`, `word-stickers`, `design-tiles`, `image-sphere`,
`image-galaxy`, `artefakt-ascii`, `jackandai-pixelize`, `pixel-scan`,
`minecraft-fire`, `humandelta-tilefield`, `kinetic-typography`, and
`ransom-note`.

## Out of Scope

- Generic scene/display-list APIs, a cross-renderer pixel buffer API, or a
  shared image/media loader.
- Pixel-identical terminal rendering, terminal true-color assumptions, or
  promoting Ratzilla buffer output as independent browser-canvas parity.
- Persisting brush strokes, text, uploaded images, or resource selections;
  applications remain authoritative for user content and persistence.

## Impact

- **Files**: effect-specific Ratcore modules where semantics are genuinely
  shared, Subwayrat renderer modules, Meteorite components/adapters, shared
  showcase fixtures, generated source/evidence tables, and docs.
- **Dependencies**: no graphics/media dependency in Ratcore. Any Canvas/web
  bindings remain feature-scoped to Meteorite; terminal adapters use existing
  Ratatui surfaces.
- **Testing**: deterministic reducer/property tests, allocation limits,
  malformed inputs, static and reduced-motion paths, Ratatui snapshots,
  mounted browser evidence for selected Canvas paths, dependency audits, and
  Cairn gates.
