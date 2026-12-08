# Motion on twos contract

The on-twos treatment holds ornamental overlay and disclosure motion on an
explicit 12-drawings-per-second pose clock. It is opt-in per mount, default
off, and subordinate to the platform reduced-motion preference. The written
contract, the reducer, and the gallery fixtures are one identity: a test in
`met-showcase/src/motion.rs` fails when a budget row or story row in this file
no longer matches `ratcore::motion_twos`.

## Resolution

`resolve_treatment(requested, reduced_motion)` is the only resolution rule:

| Requested | Reduced motion | Treatment | Pose clock |
| --- | --- | --- | --- |
| no | no | `host-default` | off |
| yes | no | `on-twos` | 12 poses/s |
| either | yes | `instant` | off; settled end state |

Reduced motion always wins. A caller that explicitly requests the treatment
still receives the settled pose when the platform asks for reduced motion. The
treatment never consults a clock, store, network, or renderer; callers advance
elapsed time and apply the sampled pose.

## Pose clock

The clock has `POSE_CLOCK_FPS = 12` declared drawings per second.

- `pose_duration_ms(poses) = poses * 1000 / 12` (integer division).
- `pose_started_ms(index) = ceil(index * 1000 / 12)`.
- One pose lasts 83 ms; twelve poses last exactly 1000 ms.
- Sampling holds a pose until the next declared start. A sample is the
  zero-based index, the transform, the first held millisecond, and the
  millisecond hold.

## Declared budgets

Pose counts and durations come from the reference recording. `Enter` is the
mount/open direction; `Exit` is the unmount/close direction. `Item stagger` is
the per-list-item delay for menus and is zero elsewhere. `Pointer every frame`
means the component's pointer-driven position (highlight, thumb, bubble) keeps
updating with the pointer instead of snapping on the pose clock. `No opacity
fades` means entry and exit must be composed with transforms, not alpha.

| Component | Enter poses | Enter duration | Exit poses | Exit duration | Total | Item stagger | Pointer every frame | No opacity fades |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| dialog | 5 | 416 ms | 3 | 250 ms | 666 ms | 0 ms | no | yes |
| popover | 4 | 333 ms | 2 | 166 ms | 499 ms | 0 ms | no | yes |
| menu | 4 | 333 ms | 2 | 166 ms | 499 ms | 83 ms | yes | yes |
| tooltip | 4 | 333 ms | 2 | 166 ms | 499 ms | 0 ms | no | yes |
| switch | 3 | 250 ms | 2 | 166 ms | 416 ms | 0 ms | no | no |
| tabs | 1 | 83 ms | 1 | 83 ms | 166 ms | 0 ms | no | no |
| accordion | 3 | 250 ms | 2 | 166 ms | 416 ms | 0 ms | no | no |
| slider | 2 | 166 ms | 1 | 83 ms | 249 ms | 0 ms | yes | no |
| toast | 4 | 333 ms | 2 | 166 ms | 499 ms | 0 ms | no | yes |

A direction with three or more drawings ends on `Pose::SETTLED`; a two-drawing
direction holds its start and overshoot drawings for the declared duration and
then completes to `Pose::SETTLED`. A one-pose direction is the settled pose for
the whole hold. `MotionPlan::settled_pose()` is the reduced-motion and
completed transition output.

## Ownership

| Decision | Owner | Surface |
| --- | --- | --- |
| Opt-in request | application | supplied flag per mount |
| Reduced-motion preference | platform adapter | supplied boolean |
| Treatment resolution | reducer | `resolve_treatment` |
| Budget and pose track | reducer | `MotionComponent::budget`, `PoseTrack::for_budget` |
| Sampling and hold duration | reducer | `PoseTrack::sample` |
| Clock, elapsed time, timer | adapter | caller-supplied milliseconds |
| Paint/transform application | renderer adapter | supplied `Pose` |
| Mount/portal lifecycle | application | application-owned |
| CSS variables or theme tokens | renderer adapter | application/renderer-owned |

The reducer makes every decision about whether the clock runs, how many
drawings exist, and what the sampled transform is. The adapter owns execution:
reading `elapsed_ms`, scheduling the next frame, applying the sampled pose,
writing CSS, and mounting or unmounting the overlay. Nothing in the reducer or
the Dioxus view starts a timer, writes storage, calls a backend, or performs
work during paint.

## Gallery stories

`met-showcase` mounts one default-off story per required component. The state
name is the only difference between mounts, so comparison mode isolates the
opt-in behavior instead of comparing two ad-hoc animations.

| Story | States |
| --- | --- |
| `motion-dialog` | default, on-twos, reduced |
| `motion-popover` | default, on-twos, reduced |
| `motion-menu` | default, on-twos, reduced |
| `motion-tooltip` | default, on-twos, reduced |
| `motion-tabs` | default, on-twos, reduced |
| `motion-accordion` | default, on-twos, reduced |
| `motion-toast` | default, on-twos, reduced |
| `motion-slider` | default, on-twos, reduced |

State mapping:

- `default`: `MotionPlan::resolve(component, false, false)`, `host-default`,
  no pose clock, no held drawings.
- `on-twos`: `MotionPlan::resolve(component, true, false)`, declared pose
  count and duration.
- `reduced`: `MotionPlan::resolve(component, true, true)`, one settled
  drawing per direction.

Each story prints its fixture identity in the form
`component|state|treatment=...|enter=N|exit=N|enter_ms=N|exit_ms=N|item_ms=N|pointer_every_frame=yes|no|no_opacity_fades=yes|no`.
The fixture identity is checked, not computed from the current clock, so a
story cannot claim a treatment it did not mount. The gallery table also shows
the `switch` budget even though the issue's required story list omits it.

## Evidence

- `ratcore/src/motion_twos.rs`: reducer, budgets, tracks, sampling, evidence.
- `met-showcase/src/motion.rs`: story fixtures, identity strings, doc-budget
  identity test, default-off isolation test.
- `met-widgets/src/mounted_motion.rs`: mounted story states, caller-owned
  clocks, and bounded `data-motion-*` facts.
- `tools/browser-accessibility-harness/src/harness/mounted_motion.rs`: pinned
  Chromium frame-hash scenario and pose assertions.
- `tools/browser-motion-frames`: the bounded encoded-frame sampling primitive.
  It is tooling-only and never feeds accessibility-tree evidence.
- `docs/motion-twos.md`: this contract; its budget and story rows are parsed by
  the fixture test.
- `docs/showcase-component-coverage.md`: story count and route coverage.

## Mounted frame evidence

`met_widgets::BrowserMountedMotionFixture` mounts every named story three times
with caller-owned elapsed time and bounded `data-motion-*` facts: story id,
resolved treatment, reduced-motion state, the declared 12 poses/s clock, the
elapsed millisecond, the sampled pose index, and the declared pose count and
duration. It starts no timer and writes no storage.

The pinned headless Chromium harness samples the mounted stage only. For each
story and direction it records BLAKE3 frame hashes of a small encoded-frame
clip at every declared pose boundary and in the middle of each 83 ms hold. The
`mounted_motion` receipt field carries schema
`rats.motion-twos.browser.v1`. The scenario proves:

- a default mount holds the settled end frame at every sampled clock value;
- an opt-in mount exposes exactly the declared number of distinct pose frames
  and completes to the settled frame the default mount shows immediately;
- a sample inside one hold is byte-identical to that pose boundary, so a
  continuous easing curve with fewer drawings cannot pass;
- a reduced-motion mount renders only the settled end frame;
- every mounted stage keeps the declared 72×48 px clip, and advancing one
  story does not change another story's frame.

Non-claims: this is a pinned Chromium encoded-frame class. It is not visual
fidelity, human perceptual review, display frame pacing, hardware compositor
behavior, cross-browser or cross-device delivery, or evidence of any
application effect. The hashes cover the sampled stage clip only.
