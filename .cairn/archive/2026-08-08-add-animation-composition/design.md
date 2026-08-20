## Context

UI motion often combines clips. A sequence starts one clip after another. A parallel group starts clips together. A stagger group applies a fixed offset between child starts.

Bevy uses animation graphs for broad blending needs. Flutter provides tween sequences and staggered intervals. Rats starts with a smaller finite plan model for deterministic UI transitions.

## Decisions

### 1. Use immutable validated plans

An `AnimationPlan` contains identified nodes and one root node. Each node is a clip reference, sequence, parallel group, or stagger group.

Validation rejects empty groups, duplicate IDs, missing references, cycles, excessive depth, excessive node count, and duration overflow. Runtime inputs cannot mutate an accepted plan.

### 2. Derive child time from one group timeline

The group player accepts the same caller-supplied logical time contract as one player. Each node derives local time from its parent time span.

A sequence sums child spans. A parallel group uses the maximum child span. A stagger group offsets each child by a fixed duration.

### 3. Preserve stable evaluation order

The evaluator returns samples in declared child order. Nested nodes use depth-first declared order.

Lifecycle events use logical event time, then declared node order, then event class. One large tick produces the same accepted state as equivalent smaller ticks, subject to the event bound.

### 4. Propagate group lifecycle operations

Pause and resume affect the group timeline. Cancel marks all active descendants as cancelled and emits bounded child cancellation events.

Completion occurs when the root node completes. A completed or cancelled group does not restart from a tick.

### 5. Resolve reduced motion before schedule evaluation

The evaluator applies each clip policy from one explicit motion preference. Snap, shorten, simplify, and no-op policies can change child spans.

The evaluator derives the effective plan schedule after policy resolution. Renderer adapters do not repair timing differences.

### 6. Bound all work and output

The plan defines or uses project limits for node count, depth, samples, and events. Validation fails before evaluation if the static structure exceeds a limit.

If one tick crosses more lifecycle boundaries than the event limit, the reducer returns a stable summarized event or a capacity diagnostic. It never allocates unbounded output.

### 7. Defer blending and value interpolation

Parallel nodes can emit more than one semantic sample for different targets or channels. Conflicting samples for one target and channel fail validation unless a later change defines an explicit blend policy.

This change does not define colors, pixels, cells, geometry, or generic interpolation traits.

## Validation Strategy

- Compare one large tick with many smaller ticks for the same final state.
- Test nested sequence, parallel, and stagger plans at every child boundary.
- Test deterministic sample and event order.
- Test pause, resume, cancel, reduced motion, and completion propagation.
- Test cycles, missing nodes, duplicates, conflicts, overflow, and capacity limits.

## Risks

- Composition can become a general graph engine. The accepted node vocabulary remains small and finite.
- Event summaries can hide individual boundaries. The summary must include the crossed range and count.
- Reduced-motion shortening can reorder events with equal times. Declared node order resolves ties.
