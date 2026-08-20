# Arlan Vault Raster Ports Specification

## Purpose

Defines bounded Rust ports and renderer adapters for the 18 raster, tile, stamp,
ASCII, sampled-image, and particle entries in the reviewed Vault catalog.

## ADDED Requirements

### Requirement: Complete raster entry batch

r[arlan_vault_raster_ports.entries] The system SHALL implement the catalogued defining behavior for exactly `pixel-brushes`, `datamosh`, `dot-cut`, `folder-embroidery`, `badge-trail`, `text-reveal`, `lego-reveal`, `word-stickers`, `design-tiles`, `image-sphere`, `image-galaxy`, `artefakt-ascii`, `jackandai-pixelize`, `pixel-scan`, `minecraft-fire`, `humandelta-tilefield`, `kinetic-typography`, and `ransom-note` as attributed Rust ports with one stable fixture and support row per entry.

#### Scenario: Similar demo cannot satisfy an entry

r[arlan_vault_raster_ports.entries.scenario]
- GIVEN an entry lacks its reviewed source mapping, defining-behavior fixture, bounded model, fallback, or target support row
- WHEN batch completion is evaluated
- THEN that exact slug MUST remain incomplete even if another port produces a visually similar artifact.

### Requirement: Finite deterministic raster models

r[arlan_vault_raster_ports.model] Shared raster semantics MUST use validated finite configuration, checked allocation arithmetic, explicit elapsed-time and entropy inputs, normalized logical interactions, supplied resource facts, pure state transitions, and stable content-free diagnostics without reading ambient clocks/RNGs or exposing a generic scene/pixel API.

#### Scenario: Replay is independent of host timing

r[arlan_vault_raster_ports.model.scenario]
- GIVEN the same accepted configuration, resource generation, seed, pointer samples, and elapsed-time sequence
- WHEN a raster reducer is replayed on any host
- THEN canonical semantic states and diagnostics MUST match, while invalid or oversized inputs MUST fail before renderer mutation or allocation beyond accepted limits.

### Requirement: Renderer-owned raster adapters

r[arlan_vault_raster_ports.adapters] Subwayrat MUST own cell quantization, glyphs, colors, buffers, and terminal scheduling; Meteorite MUST own Canvas/DOM lifecycle, pixels, device scale, browser scheduling, and context resources; each adapter MUST report exact semantic support, visual approximation, static-only support, or unsupported status with reasons.

#### Scenario: Both adapters preserve accepted semantics

r[arlan_vault_raster_ports.adapters.scenario]
- GIVEN a supported raster fixture and exact renderer capability snapshot
- WHEN Subwayrat and Meteorite project it
- THEN both MUST preserve stable port/fixture identity, accepted controls, state checkpoints, reduced-motion decision, and diagnostics, while renderer-specific pixels/cells and visual divergence remain separately evidenced.

### Requirement: Raster resource and effect boundary

r[arlan_vault_raster_ports.resources] Images, fonts, glyph masks, textures, sprite sheets, cutout manifests, audio, and user content MUST be acquired, authorized, decoded, measured, persisted, and released by applications or renderer shells; shared reducers MAY consume only bounded supplied facts and emit typed intents.

#### Scenario: Missing resource degrades without hidden acquisition

r[arlan_vault_raster_ports.resources.scenario]
- GIVEN a required image, font, fire sprite/audio, embroidery texture, or ransom cutout is absent or denied
- WHEN the port is mounted
- THEN no shared path MUST fetch a Vault URL or open a host resource, and the adapter MUST expose a documented placeholder, plain-text/static fallback, or unsupported reason.

### Requirement: Raster motion and accessibility behavior

r[arlan_vault_raster_ports.accessibility] Every raster port MUST define static/reduced-motion behavior and semantic treatment; meaningful pointer interactions MUST have focus/keyboard intent alternatives where feasible, decorative output MUST not pollute semantic trees, and unsupported alternatives MUST remain documented.

#### Scenario: Reduced motion stops unnecessary scheduling

r[arlan_vault_raster_ports.accessibility.scenario]
- GIVEN reduced motion is enabled or a decorative port is not visible
- WHEN an adapter evaluates frame scheduling
- THEN it MUST select the accepted static/snap/simplified state, preserve logical completion, expose required descriptions or controls, and MUST NOT continue an unnecessary animation loop.

### Requirement: Raster port verification

r[arlan_vault_raster_ports.verification] Completion MUST include all 18 source/notice mappings, deterministic positive and malformed fixtures, allocation-limit tests, Ratatui artifacts, selected mounted Meteorite Canvas receipts, lifecycle teardown, reduced-motion/accessibility checks, exact support rows, dependency audits, package checks, documentation, and Cairn gates.

#### Scenario: Hash evidence does not replace mounted rendering

r[arlan_vault_raster_ports.verification.scenario]
- GIVEN canonical state and snapshot hashes pass
- WHEN browser or terminal runtime support is claimed
- THEN the claim MUST also cite matching exact-target adapter/runtime evidence, and absent evidence MUST leave the cell semantic-only, approximated, compile-only, or unsupported.
