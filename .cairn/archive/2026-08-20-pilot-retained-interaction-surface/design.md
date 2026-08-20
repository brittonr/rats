## Context

The showcase draws widgets and records renderer-owned areas for later input handling. Ratcore already supplies typed hit maps, pointer routes, focus facts, and semantic generations.

The missing contract is the atomic relationship between one successful draw and the geometry that receives later events.

## Dependencies

This change depends on `support-nested-modal-focus`. A retained surface must identify the complete accepted modal stack and its top trap.

## Reference Source

The design review used `kristoferlund/ratcn` commit `ff399f23dda05751c4774d1d13a8421473db0fdc`. The reviewed concepts were its retained surface, stable identity paths, and last-successful-render routing.

Ratcn uses the MIT license. Rats rejects its engine, component trait, two-pass declaration, panic policy, and retained component instances.

The pilot uses independent renderer-owned types. No source region is approved for copying.

## Decisions

### 1. Keep the pilot in `rat-showcase`

**Choice:** The first surface type remains private to the Subwayrat showcase shell.

Promotion requires measured duplication and another named consumer through a separate Cairn.

**Rationale:** One pilot does not justify a public runtime framework.

### 2. Retain facts, not components

**Choice:** A surface contains a generation, viewport, immutable hit map, focus projection, modal projection, and bounded diagnostics.

It contains no component instances, callbacks, domain payloads, terminal handles, physical events, clocks, executors, or application state.

**Rationale:** Renderer geometry is useful across events. Durable meaning remains with its canonical owner.

### 3. Commit only after successful draw

**Choice:** Drawing builds a candidate surface. The shell commits that candidate only after `Terminal::draw` returns success.

A failed draw leaves the previous surface unchanged. Events before the first successful draw return a typed ignored result.

**Rationale:** Partial geometry must never become routable.

### 4. Use one draw pass

**Choice:** The pilot records regions during the existing draw. It does not run a second declaration pass.

If focus or layout needs a prepass, measurements must first prove the gap. A later change owns that decision.

**Rationale:** The smallest mechanism fits the current shell.

### 5. Bind every route to a generation

**Choice:** A routed proposal includes the observed surface generation, target ID, action ID, and route class.

Resize, surface replacement, or identity replacement can make this proposal stale. Stale proposals return diagnostics and produce no application effect.

**Rationale:** Geometry from an old frame cannot act as current authority.

### 6. Revalidate current authority

**Choice:** The application validates current action, context, target, revision, capability, and authorization after routing.

The last visible frame can select a geometric target. It cannot override current disabled, stale, or unauthorized state.

**Rationale:** Visible intent and effect authority are separate gates.

### 7. Keep capture lifecycle explicit

**Choice:** Pointer capture stores a typed target and observed surface generation in the shell.

If a committed surface removes that target, the shell cancels capture. Later release events cannot fall through to another target.

**Rationale:** A stale drag must not activate unrelated content.

### 8. Validate candidate surfaces

**Choice:** Candidate validation rejects duplicate targets, invalid bounds, invalid z-order policy, missing modal roots, and unbounded diagnostics.

Failure preserves the previous committed surface and reports a typed draw or surface diagnostic.

**Rationale:** Atomic replacement requires a complete valid candidate.

## Validation Strategy

- Add events-before-first-draw and last-good-surface tests.
- Simulate draw failure after candidate regions exist.
- Test successful generation replacement and resize invalidation.
- Test duplicate, hidden, disabled, pass-through, and modal regions.
- Test stale action and context generations after valid geometry routing.
- Test capture cancellation after target removal.
- Prove the surface contains no callbacks, payloads, effects, or downstream IDs.
- Run showcase, Ratcore pointer, application-runtime, authority, and Cairn checks.

## Risks

- The showcase currently mutates area vectors during drawing. Candidate isolation can require a focused shell refactor.
- Old visible geometry and current state can disagree. The two validation gates must remain separate.
- A private pilot can spread through convenience imports. Boundary checks must reject public runtime promotion.
