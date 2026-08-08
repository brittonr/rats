# Animation Composition Specification Delta

## Purpose

Defines finite sequence, parallel, and stagger plans that evaluate through the clockless animation player.

## ADDED Requirements

### Requirement: Validated animation plans

r[animation_composition.plan_model] The system MUST define immutable animation plans with stable plan, node, clip, and root identities plus explicit structural limits.

#### Scenario: Valid plan has one bounded root

r[animation_composition.plan_model.scenario]
- GIVEN a finite acyclic plan with valid clip references and one root
- WHEN the plan validator evaluates it
- THEN it returns an accepted immutable plan with deterministic derived spans and node order.

### Requirement: Deterministic composition evaluation

r[animation_composition.evaluation] The system MUST evaluate sequence, parallel, and stagger nodes from one caller-supplied logical timeline.

#### Scenario: Large and small ticks converge

r[animation_composition.evaluation.scenario]
- GIVEN two equal accepted plans and equal start state
- WHEN one plan receives a large tick and the other receives equivalent smaller ticks
- THEN both plans reach the same player state, active children, samples, and completion state.

### Requirement: Stable composition ordering

r[animation_composition.ordering] The system MUST order samples and lifecycle events by logical event time and declared node order.

#### Scenario: Equal-time children remain stable

r[animation_composition.ordering.scenario]
- GIVEN parallel or staggered children produce samples or events at equal logical time
- WHEN the evaluator returns the transition
- THEN their order follows the documented declared-node traversal and does not depend on map iteration or renderer order.

### Requirement: Group lifecycle

r[animation_composition.lifecycle] The system MUST propagate start, pause, resume, cancel, and completion through active descendants without renderer-owned state.

#### Scenario: Group cancellation settles descendants

r[animation_composition.lifecycle.scenario]
- GIVEN a group with active descendants
- WHEN the caller submits a valid cancel input
- THEN the group and active descendants become cancelled and return bounded deterministic events with no further tick progress.

### Requirement: Composition reduced motion

r[animation_composition.reduced_motion] The system MUST resolve explicit motion preference before it derives the effective schedule for a plan.

#### Scenario: Reduced plan preserves deterministic completion

r[animation_composition.reduced_motion.scenario]
- GIVEN a plan whose clips use snap, shorten, simplify, or no-op policies
- WHEN the evaluator applies reduced motion
- THEN it derives deterministic child spans, samples, events, and root completion without renderer-specific repair.

### Requirement: Bounded composition output

r[animation_composition.bounds] The system MUST bound plan depth, node count, sample count, lifecycle-event count, and duration arithmetic.

#### Scenario: Tick crosses excessive boundaries

r[animation_composition.bounds.scenario]
- GIVEN an accepted plan and a tick that crosses more events than the output limit
- WHEN the evaluator processes the tick
- THEN it returns documented summarized crossing data or a stable capacity diagnostic without unbounded allocation.

### Requirement: Composition failure boundary

r[animation_composition.failure_boundary] The system MUST reject empty groups, duplicate IDs, missing references, cycles, sample conflicts, overflow, and excessive structure.

#### Scenario: Invalid plan does not start

r[animation_composition.failure_boundary.scenario]
- GIVEN a malformed or excessive plan
- WHEN validation or start evaluation occurs
- THEN the system returns deterministic diagnostics, emits no samples, and creates no accepted group player.

### Requirement: Composition verification

r[animation_composition.verification] The system SHALL maintain positive, negative, boundary, determinism, and renderer-independence evidence for animation plans.

#### Scenario: Composition tests require no renderer

r[animation_composition.verification.scenario]
- GIVEN the animation composition test suite
- WHEN the focused Ratcore checks run
- THEN the tests require no terminal, browser, clock, filesystem, process, network, environment, or asynchronous runtime access.
