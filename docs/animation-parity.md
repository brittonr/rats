# Animation parity evidence

This document records the first shared animation parity slice.

## Implemented contract

`ratcore::animation_parity` owns renderer-neutral animation intent, timeline advancement, reduced-motion behavior, diagnostics, and shared evidence hashing. The compatibility sampler accepts explicit elapsed milliseconds. It returns progress checkpoints, completion state, effect requests, and diagnostics without reading clocks or renderer state. Its old renderer-hint projection remains a compatibility API only.

`ratcore::animation_parity` also provides the clockless runtime in `docs/animation-runtime.md`. New lifecycle code uses `AnimationClip`, `AnimationPlayer`, and `reduce_animation_player`. Mounted terminal and browser ownership is specified in `docs/animation-runtime-adapters.md`.

Renderer-owned projections stay outside the shared core:

- Subwayrat projects supported shared `fade` and `highlight` effects through the `rat-showcase` TachyonFX adapter.
- Meteorite projects the same shared IDs through CSS-oriented rows in `met-showcase`.
- Unsupported adapter requests, missing adapters, invalid timing, duplicate IDs, unknown easing, unsupported playback, and reduced-motion no-op behavior fail closed with diagnostics.

## Evidence coverage

Positive coverage:

- `ratcore::animation_parity` advances a `fade` timeline to a deterministic midpoint progress checkpoint.
- The clockless player accepts start, tick, pause, resume, cancel, and motion-preference inputs.
- The clockless player returns samples, lifecycle events, diagnostics, and schedule intents.
- Renderer-owned Subwayrat and Meteorite adapters project the same Ratcore animation ID, progress, lifecycle, and pre-projection shared hash.
- Reduced motion snaps deterministically to completion for Meteorite CSS projection.
- `theme_tokens::animation_reduced_motion_input` maps an explicit adaptive theme motion preference to the existing reducer boolean. Theme resolution does not add timeline, easing, effect, completion, or renderer policy. See `docs/theme-token-previews.md`.

Negative coverage:

- invalid timing, empty targets, duplicate animation IDs, unknown easing, unsupported effect families, and unsupported playback policies;
- time regression, invalid phase transitions, zero repeat counts, and bounded iteration summaries;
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
