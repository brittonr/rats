## Context

The existing viewport core models item count, cursor, selection, scroll offset, and visible range in logical rows. That remains appropriate for uniform terminal lists. A general collection projection must additionally cope with stable identity, renderer measurements, variable extents, reorder, insertion/removal, and lazy materialization without becoming a renderer layout engine or domain data framework.

Qt's model/view split emphasizes stable model indexes, independent selection, and proxy ordering. Flutter slivers emphasize a viewport request that lazily asks for only the children intersecting a scroll extent. Rats can combine the concepts at the pure boundary: domain owners produce an ordered identity snapshot; renderers supply checked measurements and viewport constraints; the core returns a deterministic materialization plan and scroll/anchor metadata.

## Source adoption decision

Before implementation, record immutable source/documentation identities and licenses.

| Source | Adapt | Reject |
| --- | --- | --- |
| Flutter slivers | Lazy child/materialization windows, viewport constraints, measured/estimated extents, cache/overscan extent, anchor correction | Render objects, build/layout/paint contexts, element lifecycle, scheduler, gesture arena, pixels as universal Rats units |
| Qt model/view | Domain/view separation, stable identity, independent selection, presentation ordering, insert/remove/move/reset semantics | `QObject`, signals, persistent model indexes as pointers, delegates, GUI thread, variants/property bags, or Qt callbacks in Ratcore |

Copied implementation requires identified regions and notices. The preferred algorithms are original and covered by invariant tests.

## Decisions

### 1. Preserve domain-specific identity

**Choice:** Ordered collection snapshots retain domain-specific typed item identity. Shared algorithms may be generic over an ordered/hashable ID or consume a checked scoped projection key mapped from the owning domain. The implementation must not introduce one globally interchangeable `CollectionItemId` that allows tree nodes, rows, spreadsheet coordinates, and actions to be mixed.

**Rationale:** Stable identity is essential, but type erasure would undo the semantic-identifier policy.

### 2. Separate domain ordering from viewport materialization

**Choice:** Query, sorting, filtering, tree flattening/expansion, and spreadsheet reducers produce an immutable ordered identity snapshot and generation. The virtualization core does not evaluate domain predicates; it computes measured positions, visible and overscan windows, anchor behavior, and materialization requests over the supplied order.

**Rationale:** Viewport math is reusable. Domain ordering semantics are not one universal proxy model.

### 3. Accept renderer measurements as checked evidence

**Choice:** A projection request names collection generation, measurement generation, viewport start/extent, optional uniform extent, per-item measured extents, an explicit positive estimate for unknown items, and bounded overscan. Non-finite, non-positive, overflowing, duplicate, unknown, or stale measurements fail with deterministic diagnostics.

Measurements remain adapter state and are not persisted as authoritative domain state.

**Rationale:** Terminal, DOM, and native renderers measure differently. Explicit inputs keep the algorithm pure and stale data visible.

### 4. Return a materialization plan, not rendered children

**Choice:** Output contains ordered visible and overscan item identities, logical offsets/extents in the request's coordinate space, before/after estimated extent, anchor metadata, scroll correction/request, and diagnostics. It contains no item content, widget, DOM node, style, or draw operation.

**Rationale:** The plan says what the renderer should materialize without owning how it is rendered.

### 5. Preserve anchor, active item, and selection by identity

**Choice:** Dynamic snapshots validate insert/remove/move/reset or accept a complete replacement generation. If identities survive, anchor, active, and selection references survive independent of index. Removed identities follow explicit repair policies. Duplicate or ambiguous identities reject the candidate snapshot atomically.

**Rationale:** Identity-based preservation prevents jumps and wrong-row activation after reorder/filter changes.

### 6. Make estimated-to-measured correction explicit

**Choice:** When accepted measurements replace estimates before or at the anchor, the core computes a deterministic scroll correction that preserves the anchor's visual reference point according to policy. Renderers decide when/how to apply physical scrolling and report the resulting measurement generation.

**Rationale:** Variable-height virtualization needs correction, but Ratcore must not command DOM/native scroll APIs.

### 7. Bound work and arithmetic

**Choice:** Requests validate maximum item count, measurement entries, overscan, coordinate values, and arithmetic overflow according to documented limits. The algorithm touches only the measurement/index structures needed for the requested window; tests include large sparse collections. Limits produce diagnostics rather than allocation or iteration over attacker-controlled unbounded ranges.

**Rationale:** Virtualization should not introduce an unbounded planning path.

### 8. Integrate semantics without coupling layout trees

**Choice:** The output can project collection position, set size, level where supplied by the domain order, selected/expanded/disabled state references, and materialization status into the shared semantic tree. Semantic identity persists when an offscreen item is not visually materialized according to renderer accessibility policy; unsupported full-collection exposure remains explicit.

**Rationale:** Virtualization must not make accessibility depend accidentally on mounted visual children.

### 9. Pilot a table and flattened tree

**Choice:** The table pilot covers flat order, multi-selection references, variable row estimates, reorder/removal, and scroll-to-row. The tree pilot consumes the existing flattened visible-node order and covers expansion-induced replacement, level/position/set-size, active-node repair, and large collapsed branches.

**Rationale:** Two structurally different consumers are enough to evaluate reuse without including spreadsheets or async sources.

## Validation strategy

- Preserve existing uniform viewport behavior through compatibility tests.
- Test empty/single/large collections, exact edges, uniform and variable extents, bounded overscan, sparse measurements, estimates, and arithmetic limits.
- Reject duplicates, unknown/stale measurements, stale generations, zero/non-finite extents, impossible viewport values, and ambiguous updates atomically.
- Verify insert/remove/move/reorder/reset preserve or repair anchor, active, and selection by policy.
- Compare equivalent normalized requests across adapters; where measurements differ, compare identity and invariant outcomes rather than exact ranges.
- Verify table/tree semantics and unsupported offscreen accessibility policies remain visible.
- Search Ratcore for Flutter/Qt, DOM, renderer measurement APIs, async fetch/cache, widgets, and draw types.

## Risks / Trade-offs

- Variable-size virtualization is substantially more complex than uniform rows. Keep the existing simple path and add the general path only for evidenced consumers.
- Generic identity APIs can make Rust signatures complex. Prefer focused adapter types over a large trait hierarchy.
- Accessibility trees may need offscreen nodes that visual virtualization omits. Treat visual materialization and semantic exposure as separate capabilities.
- Estimation policies can cause visible correction. Make correction data explicit and let renderers choose presentation timing.
