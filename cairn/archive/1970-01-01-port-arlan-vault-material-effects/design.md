## Context

The reference implementations encode WebGL shaders and browser setup together.
Several build text masks on Canvas; others use multipass framebuffers, blur,
bloom, chromatic offsets, procedural noise, sampled media, model/audio assets,
or thousands of glyph particles. The useful reusable layer is not WebGL itself:
it is validated control semantics, deterministic progression, capability
selection, and content/resource boundaries.

## Architecture

### Semantic parameter models

Each effect defines closed enums and validated numeric newtypes for its actual
controls: displacement/glitch intensity, light phase, wave bands, trail length,
material lighting, blur/bloom radii, reveal progress, chromatic separation,
emboss depth, symbol thresholds, CRT settings, and so on. Models name finite
pass, texture, particle/glyph, trail, and source-dimension budgets. Time,
pointer, entropy, content revision, and reduced-motion facts are explicit.

Ratcore may own those pure values, reducers, and capability decisions. It does
not own shader source, GL objects, framebuffer plans, font/image decoding, text
measurement, or arbitrary uniforms. An effect-specific projection can contain
closed semantic parameters but never backend commands or handles.

### Meteorite graphics shell

Meteorite adapters own WebGL version negotiation, extension facts, Canvas/text
masks, shader compile/link, buffers/textures/framebuffers, CSS/SVG alternatives,
requestAnimationFrame, resize/device scale, visibility, context loss/restore,
and teardown. Preparation validates all budgets before allocating a pass. A
compile/link failure is normalized to a stable effect/capability diagnostic;
unrestricted driver messages do not enter shared state or public evidence.

Shaders derived substantially from the snapshot retain an MIT notice and source
mapping. Browser adapters do not accept arbitrary downstream shader text.

### Subwayrat fallback shell

Terminal adapters may implement semantic approximations such as deterministic
glyph corruption, color bands, trails, reveal fronts, ASCII/CRT styling, or
static material swatches. Blur, bloom, refraction, 3D scar/model rendering, and
other unrepresentable operations remain explicitly approximate or unsupported.
No terminal capability is inferred from color escape support without supplied
facts.

## Resource-sensitive effects

- `gold-scar` accepts supplied model/audio availability and emits authorized
  play/stop intents; reusable code does not load `scar.glb` or `chest.mp3`.
- `sandbox` consumes an application-authorized bounded image/video source
  snapshot. Import/export/recording effects stay at the application edge.
- `midjourney` consumes caller/renderer-supplied font/glyph atlas facts and
  bounded text; no font download occurs in shared code.
- Text-based effects consume measured masks produced by the renderer, not font
  handles or Canvas objects in Ratcore.

## Per-entry defining behavior

Fixtures freeze the semantic signature of all 12 entries: burst glitch,
component rim lights, Siri ribbon bands, trail smear, liquid chrome lighting,
gradient blur glow, masked blur reveal, scar interaction/material state,
chromatic bloom split, emboss depth/light, thresholded symbol halftone, and
vortex-to-word plus CRT progression.

## Reduced motion and accessibility

Reduced motion selects a static material frame, snapped reveal, simplified
light, or no-op as catalogued. Adapters stop active loops when hidden or lost.
Decorative canvases are semantically hidden; controls expose labels, values,
keyboard operation, and a concise effect description. Media controls honor
application capability and mute facts.

## Failure behavior

Unsupported WebGL versions/extensions, excessive dimensions/pass counts,
non-finite controls, shader failure, context loss, stale content revisions,
resource denial, and terminal capability gaps produce stable diagnostics and a
static/fallback state. No partial GPU setup can mark a support row complete, and
cleanup is idempotent.
