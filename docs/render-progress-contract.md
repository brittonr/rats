# Tiled-render progress contract

The tiled-render surface is a controlled projection. The application owns the
render workflow: fetching snapshots, storing cursors, reconnecting, fetching or
expiring artifacts, exporting, cancelling, authorizing, and every backend
effect. `ratcore::render_progress` folds supplied snapshots and admitted events
into a bounded projection and a set of typed intents. `met-widgets` paints only
that projection and emits only those intents. The view, the fold, and a
painting replay perform no network, storage, or backend work.

## Ownership

| Decision | Owner | Surface |
| --- | --- | --- |
| Selected render identity | application | supplied `RenderSnapshot` |
| Generation and scene generation | application | supplied snapshot/event fields |
| Snapshot fetch and watermark | application | supplied `RenderSnapshot` |
| Event admission and replay | application | supplied `RenderEvent` sequence |
| Retention and duplicate handling | reducer | `RenderProgress::apply` |
| Completion and cancellation observations | application | snapshot field and `Phase` events |
| Artifact availability | application | `RegionArtifact` metadata |
| Projection limits | application | tightened `RenderLimits` |
| Allowed intents | reducer | `RenderProgressProjection::allowed_intents` |
| Intent construction | reducer | `RenderProgressProjection::intent` |
| Authorization and effect execution | application adapter | supplied `RenderIntent` |
| Paint and accessible description | Dioxus view | supplied projection |

## Fold inputs

`RenderSnapshot` is authoritative application state: identity, render and scene
generations, image geometry, last included event sequence (watermark), accepted
regions, retained event summaries, dropped summary count, observed phase, and
whether completion was already observed. `RenderEvent` carries the contiguous
next sequence plus the same identities and a payload: region accepted, artifact
refreshed, phase observed, connection observed, or authoritative completion.

The fold is deterministic and bounded:

- An event whose sequence is at or below the watermark is a duplicate and
  changes nothing.
- An event for another render identity is refused; a superseded render or
  scene generation is refused and recorded as a notice.
- A sequence gap enters `resnapshot-required`, records the gap, and blocks
  further events until the application supplies a fresh snapshot.
- Repeating one region identity with identical content is a duplicate; reusing
  it with different content is refused. Neither allocates another region or
  changes painted coverage.
- Region rectangles must fit the selected geometry. Aggregate region count,
  decoded bytes, update rate, and backward timestamps are bounded.
- Completion is separate from coverage. Full coverage without authoritative
  completion remains `coverage-full-awaiting-completion`.
- Cancellation is three distinct observations: requested, acknowledged, and
  confirmed. The projection never infers that backend execution stopped.

## Projection outputs

The projection carries render identity, generations, geometry, accepted regions
in identity order, painted union coverage, completion state, phase, connection,
aggregate artifact availability, retained events, dropped-event count, notices,
watermark, and allowed intents. Coverage is the union of painted rectangles, so
overlapping accepted regions cannot double-count.

## Intent matrix

The reducer chooses the allowed set. The view cannot widen it, and the adapter
cannot manufacture an intent without a projection-authorized construction.

| Projection state | Allowed intents |
| --- | --- |
| Connected, active (not cancelling, cancelled, failed, or completed), coverage present | `cancel`, `export` |
| Connected, no covered pixels, no completion | `cancel` |
| `resnapshot-required` | `request-resnapshot`, `cancel` |
| Disconnected | `reconnect`, `request-resnapshot`, `cancel` |
| Cancellation requested/acknowledged/confirmed, failed, or completed | `export` (when coverage or completion exists) |

`RenderIntent` binds the render identity, render generation, and scene
generation to the kind. The application resolves current identity, policy, and
authorization before any effect; a stale intent is refused by the application,
not by the view.

## View contract

`met_widgets::RenderProgressView` paints the stage, region tiles, coverage
meter, phase/connection/completion status, recent event summaries, notices, and
one button per allowed intent. Each button calls `projection.intent(kind)` and
forwards exactly that typed value. Rendering, replay, and painting never invoke
the intent handler. Artifact-unavailable regions are visibly marked and are
excluded from coverage rather than painted as stale content.

The accessible surface names the render progress, announces the phase status,
describes the coverage meter as pixels, exposes an ordered region description
list, and labels the control group. Responsive layout is the application's
container; the stage preserves the supplied aspect ratio.

## Fake adapter proof

`met-widgets/src/render_progress.rs` tests use a test-only
`FakeRenderAdapter` with an effect log. The proof is deliberately typed rather
than mock-heavy:

- `painting_and_replay_never_perform_adapter_effects` rebuilds the view and
  replays a snapshot while asserting the adapter recorded zero effects and the
  replayed projection is byte-equal to the uninterrupted projection.
- `the_reducer_owns_allowed_intents_and_the_adapter_only_executes_them` checks
  the connected `cancel`/`export` set, refuses `reconnect`, and shows the
  adapter creates exactly one typed effect per reducer-authorized intent with
  the bound generations.
- `a_retention_gap_narrows_the_intent_set_before_the_adapter_runs` enters the
  gap and shows only `request-resnapshot`/`cancel` reach the adapter.
- `a_cancellation_outcome_removes_the_cancel_intent` observes cancellation
  confirmation and shows only `export` remains.

The fake adapter is the only code in those tests that constructs an effect.
The reducer constructs only intents; the view only calls `on_intent`.

## Gallery fixtures

`met-showcase/src/render_progress.rs` mounts the real view over five
deterministic fixtures. Every fixture uses the identity `tile-render`, render
generation 1, scene generation 2, and geometry 320x180 (57,600 pixels). The
fixture identity is checked by a test and documented here, so a story cannot
silently drift from the state it claims.

| State | Fixture identity |
| --- | --- |
| `rendering` | `rendering|render=tile-render|gen=1|scene=2|watermark=1|regions=1|covered=28800/57600|completion=awaiting-completion|phase=rendering|connection=connected|artifact=available|intents=cancel,export` |
| `retention-gap` | `retention-gap|render=tile-render|gen=1|scene=2|watermark=0|regions=0|covered=0/57600|completion=awaiting-completion|phase=rendering|connection=resnapshot-required|artifact=available|intents=request-resnapshot,cancel` |
| `completed` | `completed|render=tile-render|gen=1|scene=2|watermark=3|regions=2|covered=57600/57600|completion=authoritative-complete|phase=completed|connection=connected|artifact=available|intents=export` |
| `cancelled` | `cancelled|render=tile-render|gen=1|scene=2|watermark=2|regions=1|covered=28800/57600|completion=awaiting-completion|phase=cancellation-confirmed|connection=connected|artifact=available|intents=export` |
| `artifact-unavailable` | `artifact-unavailable|render=tile-render|gen=1|scene=2|watermark=2|regions=2|covered=28800/57600|completion=awaiting-completion|phase=rendering|connection=connected|artifact=unavailable|intents=cancel,export` |

The `render-progress` story accepts `default` (aliasing `rendering`),
`rendering`, `retention-gap`, `completed`, `cancelled`, and
`artifact-unavailable`. The gallery demo adds a local adapter log that records
the typed intent and bound generations when a button is pressed; that log is
the only execution path in the fixture and performs no backend work.

## Elm boundary

The fold is a pure `RenderProgress` value with no Dioxus, Iced, timer, or
platform dependency. The view owns no workflow state: it receives a projection
and forwards typed intents. There is no Iced adapter for this surface; the
renderer-neutral contract is the projection plus intents.

## Mounted-browser evidence

`met-widgets::BrowserMountedRenderProgressFixture` mounts the production view
over a caller-folded projection in the pinned Chromium runtime. The scenario
folds an out-of-order accepted-region sequence, then drives duplicate region
and duplicate event delivery, a superseded scene generation, cancellation
phases, keyboard activation, intent counting, and a 390px viewport. It also
mounts fixed projections for a retention gap, an unavailable artifact, full
coverage without completion, and authoritative completion with missing
regions. A snapshot-plus-watermark replay is compared against the uninterrupted
projection inside the fixture.

The receipt field is `mounted_render_progress` with schema
`rats.render-progress.browser.v1`. It records the painted union, buffer count,
identity order, the duplicate/stale/replay/gap/artifact/completion facts, the
keyboard and narrow-layout pass, and the typed intent count. It does not claim
backend pixels, backend effects, screen-reader output, or physical input
latency; the fixture's only downstream channel is the intent handler, which
increments a counter.

The reducer tests, fake adapter proof, doc identity, and gallery fixture
identities remain the non-browser evidence. They still do not claim browser
pixels, focus behavior, or screen-reader output.
