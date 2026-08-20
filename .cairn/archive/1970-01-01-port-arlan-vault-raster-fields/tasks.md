## Phase 1: Shared rails and first fixtures

- [x] [serial] r[arlan_vault_raster_ports.model] Add validated raster-port configuration, explicit time/seed/pointer/resource inputs, checked allocation budgets, stable diagnostics, and canonical fixture encoding without a generic scene or pixel-buffer API.
- [x] [parallel] r[arlan_vault_raster_ports.model.scenario] Exercise zero/oversized dimensions, overflowing counts, non-finite parameters, stale resource generations, invalid pointer samples, elapsed-time spikes, and deterministic seeded replay.
- [x] [serial] r[arlan_vault_raster_ports.adapters] Add lifecycle-safe Subwayrat and Meteorite adapter seams, static/reduced-motion policies, and support-grade reporting.

## Phase 2: Stamp, trail, mask, and reveal ports

- [x] [parallel] r[arlan_vault_raster_ports.entries] Port `pixel-brushes` with bounded brush presets, spacing/interpolation, typed stroke intents, and deterministic stamp fixtures.
- [x] [parallel] r[arlan_vault_raster_ports.entries] Port `datamosh` with bounded block bands/displacements and fixed-seed corruption fixtures.
- [x] [parallel] r[arlan_vault_raster_ports.entries] Port `dot-cut` with supplied glyph/mask facts and negative-space dot fixtures.
- [x] [parallel] r[arlan_vault_raster_ports.entries] Port `folder-embroidery` with bounded stitch/patch placement and caller-supplied texture facts.
- [x] [parallel] r[arlan_vault_raster_ports.entries] Port `badge-trail` with finite trail capacity, explicit sample age, and deterministic decay.
- [x] [parallel] r[arlan_vault_raster_ports.entries] Port `text-reveal`, `lego-reveal`, and `pixel-scan` with explicit reveal progress, bounded fronts, and static completion fallbacks.

## Phase 3: Tile, point, ASCII, and image-derived ports

- [x] [parallel] r[arlan_vault_raster_ports.entries] Port `word-stickers` and `design-tiles` with bounded seeded layouts and collision/overflow diagnostics.
- [x] [parallel] r[arlan_vault_raster_ports.entries] Port `image-sphere` and `image-galaxy` over caller-supplied finite sample grids with checked projection and no shared image loader.
- [x] [parallel] r[arlan_vault_raster_ports.entries] Port `artefakt-ascii` and `jackandai-pixelize` with supplied glyph metrics/sample facts, finite density mappings, and terminal/browser divergence records.
- [x] [parallel] r[arlan_vault_raster_ports.entries] Port `humandelta-tilefield` and `kinetic-typography` with bounded mask/tile grids, explicit waves/light samples, and reduced-motion static fields.

## Phase 4: Resource-sensitive ports

- [x] [parallel] r[arlan_vault_raster_ports.entries] Port `minecraft-fire` with fixed 16×16/32-frame admission, deterministic healing/disturbance, supplied sprite facts, and authorized renderer-owned audio requests.
- [x] [parallel] r[arlan_vault_raster_ports.entries] Port `ransom-note` with bounded text/graphemes, supplied cutout manifest facts, deterministic seeded choices/transforms, and plain-text fallback.
- [x] [serial] r[arlan_vault_raster_ports.resources] Prove all image, font, sprite, audio, texture, and manifest acquisition remains application/renderer-owned and every absent resource has a visible fallback or unsupported reason.
- [x] [parallel] r[arlan_vault_raster_ports.accessibility] Add semantic descriptions, keyboard alternatives for meaningful interactions, decorative-output treatment, static/reduced-motion states, and quiescent hidden/unmounted scheduling.

## Phase 5: Evidence and closeout

- [x] [parallel] r[arlan_vault_raster_ports.adapters.scenario] Add Ratatui snapshots and mounted Meteorite Canvas tests for representative ports, lifecycle teardown tests, keyboard alternatives, reduced motion, and capability failures.
- [x] [serial] r[arlan_vault_raster_ports.verification] Validate all 18 source mappings and defining fixtures, package checks, browser bundle/runtime receipts, dependency boundaries, generated support rows, documentation, quality, and Cairn gates.

## Current status

The 18 effect-specific Ratcore projections, both renderer-owned gallery
adapters, six-state fixtures, deterministic Linux PTY and pinned-Chromium
receipts, lifecycle/resource denial, and closeout rails are complete. One
representative Canvas path is mounted evidence; per-effect pixels and visual
parity remain explicitly unproven.

## Validation notes

- `tools/check-arlan-vault-runtime.sh runtime` passed twice-run Linux PTY and pinned-Chromium comparison, focused package tests, artifact freshness, privacy, and failure-path checks.
- `./tools/check-workspace.sh hygiene` passed.
- `./tools/check-workspace.sh quality` ran and remains fail-closed on 4,256 workspace findings (2,114 unique unbaselined IDs across 145 files); no baseline, lint, or stable-ID policy was weakened for closeout.
