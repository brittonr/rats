# Arlan Vault raster-field ports

The raster batch has 18 effect-specific identities — `pixel-brushes`, `datamosh`,
`dot-cut`, `folder-embroidery`, `badge-trail`, `text-reveal`, `lego-reveal`,
`word-stickers`, `design-tiles`, `image-sphere`, `image-galaxy`,
`artefakt-ascii`, `jackandai-pixelize`, `pixel-scan`, `minecraft-fire`,
`humandelta-tilefield`, `kinetic-typography`, and `ransom-note` — and effect-specific deterministic Rust projections in `ratcore::arlan_vault`.
`RasterConfig` checks dimensions and sample capacity; `RasterState` carries only
explicit elapsed time, seed input, pointer samples, and caller resource
generations; `reduce_raster` is pure and rejects stale or oversized input before
projection. `RasterPortRequest`/`project_raster_ports` implement the defining
stamp, tile, mask, projection, density, fire, wave, and cutout algorithms as
bounded canonical cells.

The defining behavior remains effect-specific in the catalog: stamps,
block-displacement, masks, stitches, trails, reveal fronts, seeded layouts,
sampled projections, glyph density, fire fields, tile fields, kinetic tiles,
and cutout choices. The model does not expose a generic scene, pixel buffer,
resource loader, clock, or RNG.

Subwayrat classifies every row as an explicit cell approximation, static state,
or unsupported operation and renders a representative field through the real
`rat-showcase` PTY path. Meteorite mounts all 39 identities and representative
raster samples through its Dioxus gallery while owning visibility, capability,
context-generation, scheduling, and idempotent cleanup. The exact receipts are
`docs/generated/arlan-vault/terminal-runtime-receipt.txt` and
`browser-runtime-receipt.json`. They prove the gallery and selected renderer
paths only. The browser receipt observes one representative Canvas 2D paint;
per-effect Canvas pixels and visual parity remain at their lower semantic or
approximation grades.

Missing images, sprites, fonts, audio, and cutout manifests are caller-supplied
facts and select visible static/description/unsupported states rather than
triggering acquisition. Reduced motion completes or snaps semantic state and
makes scheduling quiescent. Meaningful pointer behavior remains typed logical
input; physical geometry, focus, keyboard routing, and resource lifetime are
renderer-owned.
