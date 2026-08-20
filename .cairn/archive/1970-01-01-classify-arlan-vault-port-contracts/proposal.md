## Why

The repository now contains an attributed, checksummed extraction of all 39
public `arlan.me/vault` studies under `references/arlan-vault`, but it does not
yet have a reviewed plan for turning those TypeScript/Canvas/WebGL/CSS studies
into Rust owned by the correct Rats layers. Starting with implementation would
invite three architectural mistakes: treating a browser drawing API as shared
state, claiming terminal parity for effects that Ratatui can only approximate,
and letting clocks, entropy, media acquisition, fonts, audio, DOM, WebGL, or
filesystem authority leak into Ratcore.

This change establishes the inventory and contracts that the three implementation
batches consume. It is planning and typed catalog work, not a graphics framework
or a visual-port completion claim.

## What Changes

- Verify the 39-entry extraction, checksums, source URLs, MIT indication, and the
  distinction between vendored source text and non-vendored media assets.
- Publish a generated port catalog assigning every entry exactly once to the
  raster-field, material/shader, or interactive-component batch.
- Record per-entry semantic inputs, mutable state, explicit time/seed inputs,
  logical pointer intents, resources, renderer capabilities, reduced-motion
  behavior, terminal degradation, evidence target, and owner.
- Define a narrow effect-port contract: Ratcore may own bounded semantic state
  and deterministic reducers; renderer crates own measurement, text shaping,
  pixels/cells, Canvas/WebGL/CSS/SVG, resources, clocks, scheduling, and device
  lifecycle.
- Record source-adoption obligations for independently translated, conceptually
  adapted, and substantially copied regions.
- Open dependent Cairns for the three implementation batches and final showcase
  parity; no batch may silently omit an entry or broaden a support claim.

## Out of Scope

- Implementing any Vault visual.
- Promoting the deferred generic cross-renderer scene-intent candidate. These
  ports use effect-specific immutable projections unless a separate promotion
  Cairn satisfies the two-maintained-consumer gate.
- Vendoring fonts, videos, sounds, images, GLB files, or third-party cutout sets.
- Treating Ratzilla as an independent graphics renderer when it consumes a
  Ratatui buffer.
- Pixel-identical terminal/browser parity.

## Impact

- **Files**: Ratcore showcase/port catalog data, generated audit tables under
  `docs/generated/arlan-vault/`, `docs/arlan-vault-port-plan.md`, focused
  validation tooling, and this Cairn delta.
- **Dependencies**: none expected. The catalog and validators are pure data.
- **Coordination**: `port-arlan-vault-raster-fields`,
  `port-arlan-vault-material-effects`, and
  `port-arlan-vault-interactive-components` depend on this change;
  `publish-arlan-vault-showcase-parity` depends on all three.
- **Testing**: checksum/manifest validation, exact roster partitioning,
  malformed catalog diagnostics, ownership/dependency checks, source-adoption
  audit validation, and Cairn gates.
