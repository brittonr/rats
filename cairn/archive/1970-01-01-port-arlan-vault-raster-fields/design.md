## Context

The source batch uses arrays, offscreen canvases, image sampling, pointer trails,
font rasterization, requestAnimationFrame, audio, and random values. The visual
algorithms are useful, but these browser mechanisms are not shared contracts.
The accepted animation and adaptive-theme models already provide explicit
progress and reduced-motion inputs; backend-neutral pointer input already owns
normalization.

## Architecture

### Effect-specific deterministic cores

Each port gets a narrow model rather than one universal canvas:

- validated dimensions/counts/radii/rates and hard allocation maxima;
- stable port/instance IDs and immutable accepted configuration;
- explicit elapsed delta or normalized animation progress;
- caller-supplied deterministic seed/entropy samples where variation matters;
- logical pointer samples/intents after renderer normalization;
- supplied prepared facts for glyph masks, image samples, sprite frames, or
  cutout choices when the algorithm needs content;
- pure next-state plus bounded projection/diagnostics.

Integer/fixed-point arithmetic is preferred for canonical fixtures. If `f32` or
`f64` is required, non-finite values and overflow are rejected and canonical
encoding records bit patterns. Every allocation is derived with checked
arithmetic before mutation.

### Renderer ownership

Subwayrat maps a model to finite Ratatui cells, theme roles, glyphs, and optional
TachyonFX polish. It records whether the result is exact at the semantic level,
cell-approximated, static-only, or unsupported. Terminal dimensions and colors
are supplied facts.

Meteorite owns canvas creation, CSS sizing, device-pixel ratio, text/image
rasterization, frame scheduling, context loss, and event listeners. Rust/WASM
adapters call browser APIs only after model admission. They tear down listeners,
RAF callbacks, and resources on unmount.

### Content and effect boundaries

`pixel-brushes` returns typed stroke/clear intents; an application decides
whether strokes are transient or persisted. `ransom-note`, image fields,
embroidery, LEGO, and fire accept caller-supplied prepared resource snapshots;
they do not fetch Vault URLs. `minecraft-fire` audio requests are typed outcomes
subject to application authorization and mute/capability facts. Text/glyph mask
creation remains renderer-owned.

## Entry acceptance

Every entry has one fixture covering its defining behavior:

- stamp spacing/shape (`pixel-brushes`);
- block displacement (`datamosh`);
- negative-space dot mask (`dot-cut`);
- bounded stitch placement (`folder-embroidery`);
- decaying badge samples (`badge-trail`);
- deterministic reveal front (`text-reveal`, `lego-reveal`, `pixel-scan`);
- bounded sticker/tile layouts (`word-stickers`, `design-tiles`);
- depth-projected sampled points (`image-sphere`, `image-galaxy`);
- glyph-density selection (`artefakt-ascii`, `jackandai-pixelize`);
- mutable/healing 16×16 state (`minecraft-fire`);
- tile-mask light field (`humandelta-tilefield`);
- tile displacement (`kinetic-typography`);
- seeded cutout selection and transforms (`ransom-note`).

A port is not complete merely because a similarly named demo exists. Its source
mapping, defining fixture, bounds, fallbacks, and target statuses must pass.

## Accessibility and reduced motion

Pointer-driven visuals expose focusable showcase controls when interaction has
meaning, with keyboard intent equivalents and text descriptions. Decorative
fields are hidden from semantic trees. Reduced motion uses a catalogued static,
snap, shortened, or simplified path and does not continue hidden animation.

## Failure behavior

Invalid configuration, dimensions, deltas, seeds, resource facts, coordinate
conversion, allocation arithmetic, or capabilities return stable content-free
diagnostics before renderer mutation. Resource absence selects a documented
placeholder/unsupported state. A failed Canvas mount or context restoration
cannot corrupt accepted shared state.
