# Arlan Vault showcase contract

The shared showcase catalog contains exactly 39 stable `vault.<slug>` fixtures,
joined to the immutable reference manifest, accepted 18/12/9 batch split,
source/notice rows, effect-specific Ratcore implementation, and renderer target
policy. Every fixture declares six bounded states:

1. defining normal behavior;
2. reduced-motion/static with quiescent scheduling;
3. missing-resource with a visible fallback;
4. capability denial with no effect execution;
5. malformed/oversized rejection with previous-state preservation; and
6. a visible unsupported-renderer row with a next action.

Generation and validation reject unknown, duplicate, missing, stale, or
contradictory source/fixture/batch/target rows. The shared catalog contains no
renderer object, generic scene, arbitrary command/property channel, resource
loader, clock, RNG, persistence owner, or effect executor.

## Renderer surfaces

`rat-showcase` enumerates all 39 identities and reports each exact terminal
classification as approximation, static, or unsupported with a divergence
reason. It renders representative real raster/material/interactive projections.
Its direct Linux PTY mode requires terminal stdin/stdout, renders through
Ratatui, restores the terminal, emits a bounded receipt, and fails without
publishing when redirected to regular files.

`met-showcase` enumerates the same 39 identities and state facts through
Meteorite-owned DOM/CSS presentation plus bounded representative Canvas 2D and
fixed WebGL projections. A renderer-local lifecycle tracks mount, visibility,
reduced motion, capability, context generation, scheduling, checked shader
setup, context events, cleanup, and remount. The gallery keeps unsupported rows visible and hides
purely decorative projection marks from semantics. Applications remain the only
owners of images, fonts, glyph masks, textures, sprite sheets, cutout manifests,
models, audio/video, uploads, export/recording, persistence, authorization, and
downstream effects.

Ratzilla may deliver the same Ratatui buffer in a browser. It is not counted as
a second graphics adapter and cannot promote Meteorite Canvas/WebGL or terminal
visual evidence.

## Evidence and generated output

- [`showcase-matrix.tsv`](generated/arlan-vault/showcase-matrix.tsv) contains
  117 exact rows: 39 each for native terminal, Ratzilla browser delivery, and
  Meteorite browser.
- [`evidence.tsv`](generated/arlan-vault/evidence.tsv) records semantic,
  renderer, motion, accessibility, resource, and next-action facts per fixture.
- [`terminal-runtime-receipt.txt`](generated/arlan-vault/terminal-runtime-receipt.txt)
  is a deterministic representative Linux PTY/Ratatui runtime receipt.
- [`browser-runtime-receipt.json`](generated/arlan-vault/browser-runtime-receipt.json)
  is a deterministic pinned Chromium mounted-gallery receipt covering all 39
  identities, one Canvas paint, fixed WebGL compile/link/clear, handled context
  events, reduced motion, capability denial, visible unsupported states,
  cleanup, remount, and console/runtime health.
- [`artifact-manifest.tsv`](generated/arlan-vault/artifact-manifest.tsv) binds
  generated docs/tables/receipts to BLAKE3 hashes and exact evidence grades.
  Reference source integrity remains separately bound by SHA-256.

Semantic, compile, snapshot, mounted runtime, screenshot, and exact GPU/platform
grades remain non-promoting. The browser receipt explicitly records
`gpu_visual_grade=runtime-no-visual-parity`; it proves only one fixed shader
compile/link/clear path under pinned software WebGL. It does not prove upstream
shader adoption, multipass WebGL, driver-induced context loss, per-effect Canvas
pixels, screenshots, or visual parity. The terminal receipt explicitly records `visual_grade=approximate-or-static`.
A representative mechanism receipt never promotes another effect unless that
exact fixture/adapter path is identified and exercised.

## Accessibility, scheduling, and non-claims

Both surfaces expose stable identities, descriptions, labelled controls,
reduced/static states, visible diagnostics, and shell-owned focus/keyboard
navigation. Meaningful effect interactions remain typed logical intents with
application authorization at the edge. Hidden, denied, reduced, cleaned, or
unmounted browser output is quiescent. Terminal and browser cleanup are
idempotent in focused tests.

The evidence does **not** claim pixel-identical terminal/browser output,
per-effect GPU execution, all browsers/GPUs/platforms, hardware pointer or
keyboard input, screen readers, terminal-native accessibility, accessibility
certification, security, release readiness, downstream integration, or
whole-product support.

## Validation

```sh
tools/check-arlan-vault-port-catalog.sh
tools/check-arlan-vault-batches.sh
./tools/check-workspace.sh arlan-vault-showcase
./tools/check-workspace.sh arlan-vault-runtime
```

The policy profile is included in the safe aggregate. The direct runtime profile
is heavier and rebuilds/runs the exact Linux PTY and pinned Chromium paths twice,
compares normalized bytes, and rejects missing browser/bundle and non-PTY
substitutions.
