## Why

Nine Vault studies are primarily controls or interaction patterns rather than
free-running effects: merging cards, squircles, cursor treatments, staged typing,
layered button depth, masked reveal, gradient controls, vector handles, and a
hover-video button. Their lasting value is typed interaction and geometry/state
logic with renderer-native presentation. Directly translating React components
would duplicate state, embed DOM assumptions, and let local gestures authorize
application effects.

## What Changes

- Port `liquid-ui`, `squircle`, `cursors`, `typer`, `color-depth`,
  `ghosty-reveal`, `dia-gradient`, `vector-editor`, and `amo` to Rust models and
  Rats renderer adapters.
- Define validated state, geometry/parameter values, logical inputs, typed
  intents, controlled/uncontrolled ownership, and deterministic animation
  checkpoints.
- Add Subwayrat components or explicit terminal fallbacks and Meteorite Dioxus
  components with DOM/CSS/SVG/video lifecycle owned by the renderer.
- Route pointer/keyboard input through existing adapter boundaries, provide
  focus/semantic behavior, and make reduced motion explicit.
- Keep video acquisition/playback authorization and document persistence at the
  application edge; reusable components emit intent only.

## Out of Scope

- A generic geometry scene, DOM abstraction, CSS-in-Ratcore layer, arbitrary
  SVG path runtime, or a full design/vector document editor.
- Persisting vector paths, control presets, reveal media, or button videos.
- Treating hover as the only activation mechanism or autoplay availability as a
  reusable component guarantee.
- Pixel-identical corners, gradients, masks, and video behavior in terminals.

## Impact

- **Files**: effect-specific Ratcore models where semantics are shared,
  Subwayrat widgets/fallbacks, Meteorite Dioxus components, showcase fixtures,
  source/evidence tables, interaction replay artifacts, and docs.
- **Dependencies**: no DOM, CSS, SVG, media, or renderer dependency in Ratcore.
  Browser-specific APIs remain in Meteorite.
- **Testing**: pure geometry/transition tests, controlled-state and intent tests,
  pointer/keyboard parity, semantic/accessibility checks, reduced motion,
  renderer snapshots, mounted browser interaction receipts, authority checks,
  and Cairn gates.
