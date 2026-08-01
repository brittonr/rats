## Context

Graphics abstraction is attractive because nodegraph and canvas geometry appear renderer-neutral. The hard boundaries are less uniform: terminal output quantizes to cells and glyphs, DOM may prefer semantic elements or SVG, native GPU renderers need paths/resources/text layout, and every target owns clipping precision, fonts, image decoding, compositing, and invalidation. A shared scene is justified only if it preserves useful intent without becoming a renderer or duplicating application models.

This change is an evaluation. It may define plain candidate fixture data and validators to make trade-offs concrete, but it cannot create a public production API or add a graphics dependency. Promotion opens a focused pilot with its own support matrix and implementation evidence.

## Source adoption decision

Before evaluation claims are finalized, record immutable source/documentation identities, licenses, and copied-versus-adapted status.

| Source | Concepts to evaluate | Concepts not accepted by default |
| --- | --- | --- |
| Vello | Immutable scene encoding, transforms, clips, layers, stable resources, batched renderer boundary | Vello/wgpu types or GPU resource ownership in Ratcore |
| Skia / Piet | Save/restore-like transform and clip discipline, path/paint separation, renderer capability boundaries | Skia/Piet objects, unrestricted paint API, text/image/raster assumptions, native handles |
| egui | Stable interaction IDs, explicit interaction sense, frame response summary, shape lists | Immediate-mode domain mutation during view, global UI memory, renderer input/output types, frame lifecycle in Ratcore |

No source code should be copied for an evaluation fixture. If later work copies implementation, it must record regions and notices in the pilot Cairn.

## Decisions

### 1. Require a two-maintained-consumer gate

**Choice:** Promotion requires at least two maintained renderer targets with a concrete need for the same scene intent and evidence that the model removes duplicated semantic geometry or interaction policy. An experimental Iced target can add evidence but cannot be the only second consumer.

**Rationale:** One renderer plus a hypothetical target is not enough to stabilize a public graphics vocabulary.

### 2. Inventory intent before drawing operations

**Choice:** Classify existing data into:

- domain state already owned by nodegraph/canvas/chart/etc.;
- possible pure scene intent;
- renderer-owned layout/measurement;
- renderer-owned paint/resource execution;
- intentionally divergent behavior.

The candidate scene cannot duplicate node positions, selection, action enablement, animation timelines, or semantic state as a mutable source of truth.

**Rationale:** A display list should be a projection, not another application model.

### 3. Evaluate a deliberately small candidate vocabulary

**Choice:** Candidate fixtures may represent stable scene/item identity, generation, ordered groups/items, affine transforms, rectangular clips, z/layer order, rectangles, lines/polylines, circles, fill/stroke intent through semantic theme roles, and optional pointer hit target metadata. Every value uses explicit validated units/precision policy.

Text, images, arbitrary paths, filters, blend modes, shadows, gradients, and renderer resources remain excluded unless the feasibility matrix proves a bounded representation and two consumers.

**Rationale:** Basic geometry can test the seam without prematurely solving font and graphics-resource portability.

### 4. Prefer immutable projection plus generations

**Choice:** The candidate is an immutable ordered scene projection with stable IDs and generation/hash metadata. Incremental change may be represented as changed item IDs for evaluation, but renderer damage regions, GPU cache commands, and scheduling remain renderer-owned.

**Rationale:** Deterministic fixtures and replay benefit from immutable scenes; optimization hints should not become unproven shared requirements.

### 5. Derive interaction geometry from the same accepted projection

**Choice:** Evaluate whether items carrying hit identity and interaction sense can project immutable pointer hit regions using the same accepted transforms, clips, visibility, and z-order. Pointer events and route/capture policy remain in the existing pointer core; the scene must not invent a second input router.

**Rationale:** The strongest likely benefit is preventing visible geometry and hit maps from drifting.

### 6. Keep semantic and visual trees separate

**Choice:** Scene items may reference semantic IDs for adapter correlation, but the accessibility semantic tree remains the source of roles, names, states, relationships, and actions. Invisible semantic nodes and non-semantic decorative scene items are both permitted.

**Rationale:** Paint order is not an accessibility hierarchy.

### 7. Evaluate renderer feasibility honestly

**Choice:** The matrix records, per candidate operation and target, supported, approximated, unsupported, or untested status; unit/precision mapping; clipping/layer behavior; hit-map derivation; expected visual divergence; runtime evidence needed; and maintenance cost. Terminal glyph approximation cannot satisfy exact path/paint support.

**Rationale:** A scene API is only useful if its limitations are visible before implementation.

### 8. Distinguish deterministic encoding from rendering evidence

**Choice:** Candidate fixtures use canonical ordering/serialization and hashes to compare intent. These artifacts are semantic evaluation evidence only. They cannot satisfy DOM, terminal, or native render snapshots or runtime smoke.

**Rationale:** Valid bytes do not prove a graphics backend can render them.

### 9. Close with promote, defer, or reject

**Choice:** Promotion requires named pilot consumers, bounded operation set, ownership, dependency plan, accessibility/input strategy, runtime/snapshot evidence plan, and public/private API decision. Defer records triggers. Reject records why renderer-owned projections are preferable. Any implementation occurs in a new Cairn.

**Rationale:** The evaluation should prevent accidental API creep.

## Validation strategy

- Validate inventory rows for owner, evidence, duplication claim, renderer status, divergence reason, and next action.
- Validate candidate fixtures for stable IDs, deterministic ordering, finite/unit-safe transforms and geometry, balanced group/clip structure, known theme roles, valid hit targets, and generation/hash freshness.
- Test malformed IDs, duplicate items, non-finite/overflow transforms, invalid clips, unknown roles, stale semantic/hit references, unsupported operations, and excessive limits.
- Compare feasibility claims for terminal, DOM/SVG/canvas, and Iced/native separately.
- Prove no new graphics dependency or renderer type enters Ratcore/workspace defaults.
- Verify closeout decision satisfies all required evidence and opens a new Cairn before implementation.

## Risks / Trade-offs

- Even a small scene vocabulary can expand toward a full graphics API. The promotion gate and separate pilot prevent evaluation fixtures becoming a public API accidentally.
- Terminal approximation may make shared shape semantics too weak. Rejection is an acceptable outcome.
- Paths and text are where graphics abstractions become difficult. Excluding them may also make the candidate too limited; the feasibility matrix should say so directly.
- Shared hit geometry can still diverge if renderers apply local layout after scene projection. A future pilot must define exactly where final geometry becomes accepted.
