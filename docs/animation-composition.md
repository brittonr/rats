# Animation composition

Ratcore provides finite animation plans for sequence, parallel, and staggered UI motion.

The composition reducer uses one caller-supplied logical timeline. It does not read clocks or run renderer effects.

## Plan model

`AnimationPlanId` and `AnimationNodeId` are stable identity types. Each plan has one root and a deterministic node declaration.

A node is one of these types:

- a clip leaf;
- a sequence group;
- a parallel group;
- a stagger group with a fixed offset.

`validate_animation_plan` checks the complete raw plan. An invalid plan does not create an accepted `AnimationPlan`.

Validation rejects empty groups, duplicate IDs, missing references, cycles, excessive depth, excessive node count, excessive sample capacity, duration overflow, and concurrent sample conflicts.

A sample conflict occurs when concurrent clips use the same target and effect family. This version does not define blending.

## Schedule

A sequence adds child spans. A parallel group uses the longest child span. A stagger group offsets each child start.

The evaluator traverses children in declared order. It does not use map iteration for sample order.

Lifecycle events use logical offset, declared leaf order, and event class. A summary event replaces excessive boundary events.

## Group lifecycle

`AnimationGroupPlayer` accepts the same explicit inputs as one animation player:

- `Start`;
- `Tick`;
- `Pause`;
- `Resume`;
- `Cancel`;
- `MotionPreferenceChanged`.

The reducer returns group state, descendant state, samples, lifecycle events, diagnostics, and a schedule intent.

Cancellation settles all active descendants. A completed or cancelled group rejects later ticks.

## Reduced motion

The evaluator applies motion preference before it derives the plan schedule.

Snap and no-op clips have zero effective span. Shortened clips use half duration. Simplified clips keep their span and use the simplified semantic effect family.

Renderer adapters do not repair reduced-motion timing.

## Limits

Each plan sets limits for nodes, depth, samples, and events. Project hard limits prevent a plan from selecting unbounded values.

Duration arithmetic is checked. The reducer does not allocate unbounded event or sample output.

## Verification

Focused Ratcore tests cover validation, nested schedules, large-tick convergence, stable order, lifecycle operations, reduced motion, overflow, conflicts, and output summaries.

Run this profile from the repository root:

```bash
./tools/check-workspace.sh ratcore
```
