# Animation runtime

Ratcore now provides a clockless animation player.

The player uses caller-supplied logical time. It never reads a clock, starts a timer, opens a renderer handle, or runs an effect.

## Contract

`AnimationId` and `AnimationTargetId` are separate identity types. Equal text does not merge the two domains.

`AnimationTime`, `AnimationDuration`, and `AnimationDelay` are separate time roles. Duration must be more than zero. Delay can be zero.

`AnimationClip` is immutable. It contains the identity, target, effect family, duration, delay, easing, finite playback, and reduced-motion policy.

`AnimationPlayer` is mutable state. The reducer changes it only from explicit inputs.

The reducer accepts these inputs:

- `Start`
- `Tick`
- `Pause`
- `Resume`
- `Cancel`
- `MotionPreferenceChanged`

The reducer returns the next player, samples, lifecycle events, diagnostics, and a schedule intent.

## Playback

Playback is finite. The first contract supports one iteration or a positive repeat count.

A repeat uses one direction policy. The policy is forward, reverse, or ping-pong.

A large tick can cross many iterations. The reducer emits completed-iteration events in stable order. If the event bound is full, the reducer emits a summary event.

Completion uses timeline progress. Easing can change sample progress, but easing cannot extend or complete the timeline.

## Reduced motion

The caller supplies the current motion preference. The clip supplies the reduced-motion policy.

The policy can keep full motion, snap, shorten, simplify, or no-op.

Snap completes the player and emits one snap sample. No-op completes the player and emits no sample. Shorten uses half duration, with a one-millisecond minimum. Simplify keeps the timeline and marks the sample family.

## Compatibility boundary

The existing `AnimationIntent` API remains available. It keeps the elapsed-millisecond sampler and the renderer projection helpers.

New lifecycle code must use `AnimationClip`, `AnimationPlayer`, and `reduce_animation_player`.

Renderer adapters still own clocks, frame requests, visual effects, cleanup, and final scheduling. The mounted-tabs adapters and migration rules are in `docs/animation-runtime-adapters.md`.

## Preference sources

No renderer reads motion preference inside `view` or `render`. Each shell observes the platform fact and sends it into its update:

- Meteorite attaches a `prefers-reduced-motion` media-query listener and dispatches `AppMessage::ReducedMotion(bool)`; the showcase exposes the value as `data-met-runtime-reduced-motion`.
- The Ratatui showcase declares a one-shot `subscription.motion-preference` source; the runtime reads `RATS_REDUCED_MOTION` (terminal hosts expose no standard preference API) and delivers `Message::MotionPreference`. Reduced motion drops the frame-timer subscription.
- Iced probes `RATS_REDUCED_MOTION` and the GNOME `enable-animations` setting through a startup task and maps the result to `AnimationReducedMotionPolicy::Snap` or `FullMotion`.

The shells map the observation to an existing policy; they do not add a second animation model.

Finite sequence, parallel, and stagger plans build on this player contract. See `docs/animation-composition.md`.

## Evidence

Focused Ratcore evidence covers:

- typed identity and time roles;
- start, tick, pause, resume, cancel, and schedule outputs;
- time regression and invalid transition preservation;
- delay, easing, completion, repeat, reverse, and ping-pong boundaries;
- snap, shorten, simplify, and no-op reduced-motion policies;
- compatibility sampler behavior.

Run this profile from the repository root:

```bash
./tools/check-workspace.sh ratcore
```
