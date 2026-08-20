## Why

Twelve Vault studies depend on shaders, multi-pass blur/compositing, procedural
material lighting, CRT distortion, 3D resources, or GPU-scale particle/text
work. Their controls and animation semantics can be Rust, but claiming a direct
Ratatui equivalent would be misleading and putting GLSL/WebGL resources in
Ratcore would violate established renderer boundaries.

This change ports the effects through a capability-driven model: bounded shared
parameters and deterministic timelines where useful, renderer-owned shader and
resource execution, and explicit terminal approximations or unsupported rows.

## What Changes

- Port `glitch-word`, `ai-lights`, `siri-wave`, `fade-motion`, `chrome`,
  `blur-glow`, `blur-reveal`, `gold-scar`, `chroma-glow`, `emboss`, `sandbox`,
  and `midjourney` to Rust-hosted Rats components/adapters.
- Define finite typed material parameters, pass/resource budgets, explicit time,
  seed, pointer, and reduced-motion inputs, and stable capability diagnostics.
- Add Meteorite Rust/WASM WebGL/Canvas/CSS adapters with checked shader compile,
  context-loss, resource cleanup, and application-owned media import.
- Add Subwayrat semantic/cell approximations only where reviewed; otherwise
  expose static descriptions or unsupported reasons instead of fake parity.
- Preserve shader/source attribution and keep referenced GLB, audio, images,
  fonts, videos, and user uploads outside Ratcore and outside the snapshot.

## Out of Scope

- A generic shader graph, shared WebGL abstraction, public scene IR, software
  GPU in Ratcore, or arbitrary shader execution supplied by downstream callers.
- Guaranteeing a shader runs on every browser/GPU or that terminal cells match
  blur, bloom, refraction, depth, blend, CRT, or 3D material output.
- Upload persistence, media authorization, audio playback policy, or resource
  caching in reusable components.

## Impact

- **Files**: effect-specific pure parameter/state modules, Meteorite graphics
  adapters/components and shader assets, Subwayrat fallback adapters, showcase
  fixtures, generated capability/source/evidence records, and docs.
- **Dependencies**: no GPU, image, font, audio, or browser dependency in Ratcore.
  Any web bindings are scoped to Meteorite's browser target and audited.
- **Testing**: parameter and pass-budget tests, shader fixture/source checks,
  context lifecycle tests, reduced-motion/fallback tests, mounted browser
  receipts on exact targets, terminal approximation snapshots, and Cairn gates.
