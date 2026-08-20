## Why

TachyonFX is a good fit for adding visual polish to the Ratatui side because it operates on rendered terminal buffers and currently targets the same Ratatui generation used by this workspace. Adding it directly to shared crates would make the eventual Meteorite parity path harder, because Meteorite needs DOM/CSS/Dioxus animation semantics rather than terminal-cell shader effects.

This change creates a safe first slice: evaluate and adopt TachyonFX only where Subwayrat owns terminal rendering, while making the dependency boundary explicit so parity work can later introduce shared animation semantics in `ratcore` and renderer-specific adapters.

## What Changes

- Add TachyonFX as an explicitly-featured dependency only for a Subwayrat app shell, showcase, or renderer-owned adapter.
- Keep `ratcore`, Meteorite crates, and default reusable widget crates free of TachyonFX.
- Disable TachyonFX default features unless a focused follow-up approves runtime DSL strings.
- Add deterministic showcase/snapshot coverage that drives effects with fixed elapsed-time inputs.
- Record the dependency decision in Ratatui integration evidence so the later parity Cairn can build on it rather than reverse it.

## Impact

- **Files**: root and/or Subwayrat manifests, a small Subwayrat effects adapter or showcase module, Ratatui coverage docs, renderer parity docs if rows are introduced, and this Cairn delta under `ratatui-integration`.
- **Testing**: baseline and post-change `rat-showcase` checks, focused adapter tests with fixed elapsed durations, negative checks for disabled/default feature leakage, `subwayrat-web` boundary checks when relevant, and Cairn validation/gates when available.
