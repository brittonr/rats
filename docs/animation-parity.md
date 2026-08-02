# Animation parity evidence

This document records the first shared animation parity slice.

## Implemented contract

`ratcore::animation_parity` owns renderer-neutral animation intent, timeline advancement, renderer adapter projection, reduced-motion behavior, diagnostics, and BLAKE3 evidence hashing. The pure reducer accepts explicit elapsed milliseconds and returns progress checkpoints, completion state, emitted effect requests, and deterministic diagnostics without reading clocks, renderer state, terminal handles, browser APIs, files, process state, or environment variables.

Renderer-owned projections stay outside the shared core:

- Subwayrat projects supported shared `fade` and `highlight` effects through the `rat-showcase` TachyonFX adapter.
- Meteorite projects the same shared IDs through CSS-oriented rows in `met-showcase`.
- Unsupported adapter requests, missing adapters, invalid timing, duplicate IDs, unknown easing, unsupported playback, and reduced-motion no-op behavior fail closed with diagnostics.

## Evidence coverage

Positive coverage:

- `ratcore::animation_parity` advances a `fade` timeline to a deterministic midpoint progress checkpoint.
- `ratcore::animation_parity` projects the same animation ID and progress to Subwayrat/TachyonFX and Meteorite/CSS adapters.
- `met-showcase` displays CSS projection rows and BLAKE3 artifact evidence.
- `rat-showcase` drives a TachyonFX `EffectTimer` from explicit elapsed time and displays the selected dependency policy.
- Reduced motion snaps deterministically to completion for Meteorite CSS projection.
- `theme_tokens::animation_reduced_motion_input` maps an explicit adaptive theme motion preference to the existing reducer boolean; theme resolution does not add a timeline, easing, effect, completion, or renderer policy. See `docs/theme-token-previews.md`.

Negative coverage:

- invalid timing, empty targets, duplicate animation IDs, unknown easing, unsupported effect families, and unsupported playback policies;
- missing renderer adapter support for unsupported Subwayrat effect families;
- reduced-motion no-op diagnostics;
- renderer parity rows that omit complete/partial evidence or gap next actions.

## Validation

Focused checks run for this slice:

```bash
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh met-showcase
nix develop ./ratcore -c cargo test -p rat-showcase
nix develop ./ratcore -c cargo tree -e features -i tachyonfx -p rat-showcase
```

The TachyonFX feature tree shows only `tachyonfx feature "std"` under `rat-showcase`; default features and the `dsl` feature remain disabled.
