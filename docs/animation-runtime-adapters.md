# Animation runtime adapters

Subwayrat and Meteorite now own mounted-tabs animation adapters. The adapters consume Ratcore values. They do not give clocks, terminal handles, DOM nodes, tasks, or callback objects to Ratcore.

## Ownership

| Concern | Owner |
| --- | --- |
| Tab selection and commit authorization | Tabs caller and shared tabs reducer |
| Player state and deterministic evaluation | Ratcore value owned by the renderer adapter |
| Clock reads and logical-time conversion | Terminal or browser shell |
| Frame scheduling and wake-up translation | Terminal or browser shell |
| Target lookup and mounted generation | Renderer adapter |
| Visual mechanism | TachyonFX terminal layer or Meteorite CSS |
| Cleanup and pending host work | Renderer adapter and shell |

A focus move or selection proposal does not start animation. The caller first accepts and applies `SelectionCommitted`. The adapter then extracts the committed `TabId` and starts presentation. Animation cannot delay, reject, repair, or write selected-tab state.

## Shared runtime slot

`AnimationRuntimeSlot` stores one player and one caller-supplied `AnimationSurfaceGeneration`. A rapid accepted commit cancels and replaces the slot. A stale generation, removed target, late tick, inactive slot, or malformed target returns a stable status and does not perform a renderer mutation.

The shell supplies every `AnimationTime`. Ratcore returns `AnimationScheduleIntent`; the shell translates it to a poll timeout, redraw request, framework frame request, or no work.

Unmount, terminal teardown, target removal, and surface replacement call `cleanup`. Cleanup cancels the player before the shell removes pending host work. Later ticks return `TargetRemoved` and no projection.

## Renderer projections

`SubwayTabsAnimationRuntime` maps the semantic `highlight` sample to a region-bounded terminal effect. `apply_terminal_animation_region` accepts the tab region explicitly. Tests verify that adjacent cells do not change. If the capability is unavailable, the adapter snaps and returns `MissingCapability`.

`MeteoriteTabsAnimationRuntime` maps the same sample to `met-tab-animation-highlight` and a progress CSS custom-property value. Dioxus owns DOM lookup and class application. CSS transition events do not complete the shared player. If CSS capability is unavailable, the adapter uses `met-tab-animation-snap` and returns `MissingCapability`.

Both adapters expose the shared full-motion, snap, shorten, simplify, and no-op policies. The shell supplies motion preference as a fact. Ratcore applies the policy before either renderer projects the result.

## Evidence and hashes

`shared_animation_state_hash` hashes only shared animation ID, target ID, player phase, logical checkpoint, completed iterations, direction, progress, lifecycle events, schedule intent, and diagnostics. Its function signature cannot accept renderer labels, CSS, terminal cells, handles, artifact paths, or divergence text.

At equal start, midpoint, completion, replacement, reduced-motion, and cleanup checkpoints, both adapters derive the same shared hash. Renderer frames remain different:

| Renderer | Renderer artifact | Expected divergence |
| --- | --- | --- |
| Subwayrat | bounded terminal cell values and TachyonFX effect class | Cell effect and terminal redraw timing |
| Meteorite | CSS class and progress variable | Browser style and framework frame timing |

Focused unit evidence covers accepted and ignored triggers, midpoint and completion, rapid replacement, stale generation, time regression, removed targets, missing capability, reduced-motion policies, bounded terminal regions, browser CSS projection, and late cleanup work. Existing mounted tabs checks continue to prove the terminal PTY and pinned browser lifecycle boundaries.

## Compatibility

`AnimationIntent`, `AnimationRendererAdapter`, and old projection helpers remain compatibility APIs. They return classified implementation hints for existing showcase evidence. New runtime code must use `AnimationClip`, `AnimationPlayer`, `AnimationRuntimeSlot`, and renderer-owned projection modules. No new code should branch on `AnimationRendererAdapter`.

## Validation

Run from the workspace root:

```bash
./tools/check-workspace.sh ratcore
nix develop ./ratcore -c env CARGO_TARGET_DIR=target/animation-runtime-adapters cargo test -p rat-widgets tab_bar::animation_runtime
nix develop ./ratcore -c env CARGO_TARGET_DIR=target/animation-runtime-adapters cargo test -p met-widgets tabs::animation_runtime
./tools/check-workspace.sh mounted-tabs-runtime
cairn validate --root .
```
