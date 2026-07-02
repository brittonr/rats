## Design

### Boundary

TachyonFX is renderer-owned terminal polish for this slice. It may be used by `rat-showcase` or a Subwayrat-only effects adapter, but it must not become part of `ratcore` or Meteorite. Reusable `rat-*` crates may expose optional hooks only when the hook is data-oriented and does not require TachyonFX by default.

### Functional core and imperative shell

The functional core for this slice is small and deterministic: choose which effect family to run, compute elapsed progress from explicit inputs, and describe the target region or showcase state without reading clocks or terminal state. The imperative shell owns the actual TachyonFX `EffectManager`, buffer mutation, frame timing, and terminal draw loop wiring.

If implementation discovers shared logic beyond adapter selection, that logic should move to the follow-up animation parity Cairn instead of growing a TachyonFX-shaped API in reusable crates.

### Feature policy

The dependency should be declared with explicit features, preferably `default-features = false` and `features = ["std"]` for the native showcase path. The `dsl` feature remains off unless a separate change accepts runtime effect strings, parser dependency surface, validation, and failure behavior.

### Validation

Positive validation should render fixed elapsed-time effect steps into deterministic buffers or snapshots. Negative validation should prove that unsupported effect IDs, disabled features, zero-sized areas, and missing terminal-effect support produce safe no-ops or deterministic diagnostics.

Meteorite validation is limited to proving no new dependency or semantic requirement leaked into the Dioxus side. Full cross-renderer animation parity belongs to `define-animation-renderer-parity`.
