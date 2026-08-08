## Context

The reference components mix React state, browser events, CSS/SVG geometry,
media playback, and visual controls. Rats already has typed action/input/focus
contracts, renderer-neutral animation progress, shared theme semantics, and a
strict downstream authority rule. Ports should reuse those contracts rather
than introduce effect-local physical key vocabularies or mutable application
state.

## Architecture

### Controlled semantic models

Each component exposes validated configuration and a pure projection/reducer.
State-changing interactions produce typed intents. The caller decides whether
to commit them and supplies the next authoritative snapshot. Local ephemeral
state is limited to pointer capture/drag samples, hover/focus presentation,
animation progress, or media readiness owned by the renderer.

Logical coordinate roles use distinct validated types where mixing them is
unsafe. Geometry is effect-specific: liquid card joins, superellipse sampling,
vector control points/bounds, mask/reveal progress, gradient bars, and typer
character phases. This change does not publish the deferred generic scene IR.

### Renderer adapters

Subwayrat owns terminal layout, cell hit regions, glyphs, focus, mouse capture,
and approximate rendering. Effects without truthful cell representations expose
controls/state descriptions and unsupported visual-operation reasons.

Meteorite owns DOM structure, CSS variables/gradients/masks, SVG path rendering,
video elements, pointer capture, measurement, observers, and cleanup. Both
normalize physical inputs into existing logical input/action contracts before
calling reducers.

### Entry semantics

- `liquid-ui`: bounded card set, drag intents, join topology/softness; SDF paint
  remains renderer-owned.
- `squircle`: validated dimensions/exponent/radius and sampled outline facts.
- `cursors`: semantic cursor mode/target state; physical pointer and frosted
  paint remain local.
- `typer`: grapheme-aware phase sequence and explicit progress.
- `color-depth`: closed technique/preset controls mapped to theme roles.
- `ghosty-reveal`: direction/softness/progress over caller content.
- `dia-gradient`: bounded bars/colors/curve/blur/reveal controls.
- `vector-editor`: bounded control points, selection/drag intents, derived
  bounds/path projection; not a persisted document authority.
- `amo`: hover/focus/activation media intent and poster/fallback state over a
  caller-authorized source.

## Authority and effects

Vector edits, selected presets, typed text, content identity, and revisions are
caller-owned. Components never shadow-persist. `amo` may request play, pause, or
reset, but the application/browser shell validates current capability,
authorization, source revision, and autoplay policy immediately before effect.
Equal local IDs never replace downstream identities.

## Accessibility and motion

Every meaningful component has semantic identity, focus behavior, keyboard
operation, labelled controls, and a non-hover path. Dragging has keyboard step
intents where practical. Reduced motion snaps/simplifies typer, reveal, gradient,
liquid, and video transitions; `amo` retains a poster and explicit activation.
Decorative cursor output never replaces the platform pointer or focus ring.

## Failure behavior

Malformed geometry, excessive points/cards/bars/text, stale revisions,
unsupported physical operations, missing layout, denied media, autoplay failure,
and invalid transitions return deterministic diagnostics or typed effect
outcomes. Rejection preserves the last accepted caller snapshot and performs no
application effect.
