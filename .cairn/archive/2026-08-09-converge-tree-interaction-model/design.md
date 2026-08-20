## Context

Ratcore computes visible rows from `TreeData`, but it does not own the complete interaction model. Subwayrat stores cursor indexes, expanded IDs, scroll offsets, and cached rows. Meteorite stores only an expanded string set and repeats transition logic in DOM handlers. Tree replay stores another expanded set, active index, selection, and cancellation state.

The shared seam is semantic tree interaction. Renderer geometry and application authority remain outside this seam.

## Decisions

### 1. Use stable tree identities

**Choice:** The shared catalog uses a validated `TreeNodeId`. It stores parent identity, order, label, disabled state, and generation.

Renderer adapters map existing public IDs to this identity. A vector index cannot become durable identity. Equal strings or integers from another authority domain require an explicit adapter.

**Rationale:** Stable identity survives insert, remove, reorder, expand, and collapse operations.

### 2. Separate accepted interaction state from projections

**Choice:** The model stores the accepted catalog, expanded identities, active identity, and navigation policy. Visible rows and position metadata are derived projections.

Scroll offsets, viewport height, measured rows, hit maps, and focus handles remain adapter state.

**Rationale:** Cached visible rows and renderer geometry can become stale. The reducer must use accepted catalog state.

### 3. Keep selection caller-controlled

**Choice:** Activation returns `SelectionProposed(TreeNodeId)`. Cancellation returns a typed close or cancel intent. The tree reducer does not execute an application action.

A replay fixture can use a small test caller that records the proposed selection. A downstream adapter must attach current application authority before execution.

**Rationale:** Tree interaction can propose selection. It cannot authorize a downstream command.

### 4. Define semantic messages

**Choice:** The reducer accepts messages for previous, next, first, last, parent, first child, expand, collapse, toggle, focus identity, activate, cancel, and catalog replacement.

Physical key names and pointer coordinates do not enter the reducer. A pointer adapter supplies a validated node identity after hit testing.

**Rationale:** The same message sequence can run in plain tests and all adapters.

### 5. Repair by identity

**Choice:** Catalog replacement and collapse preserve the active identity when it remains visible and eligible. Otherwise, policy selects the nearest visible ancestor or the first eligible row.

Invalid catalogs, stale generations, unknown identities, and no eligible rows preserve the last accepted model. Each rejection returns a deterministic diagnostic.

**Rationale:** Index clamping can select an unrelated node after structural changes.

### 6. Project one semantic source

**Choice:** The shared projection contains ordered visible rows, level, position, set size, expanded state, active state, disabled state, and eligible actions.

The accessibility semantic tree and renderer views consume this projection. Adapters do not recompute traversal or expand policy.

**Rationale:** Behavior, visible order, and accessibility facts must describe the same model.

### 7. Make production and replay share the reducer

**Choice:** `rat-tree`, `met-tree`, and `TreeReplayTarget` delegate semantic transitions to the production reducer.

Replay retains bounds, step validation, assertion formatting, and evidence hashing. It does not implement tree navigation or repair.

**Rationale:** Replay must prove production behavior, not a parallel model.

### 8. Do not add a universal trait

**Choice:** The tree family uses domain-specific model, message, transition, intent, projection, and diagnostic types.

The existing `met-hooks` binding can store the model. Ratcore does not require a framework trait.

**Rationale:** The accepted architecture standardizes a transition shape, not one type hierarchy.

## Validation Strategy

- Validate duplicate, empty, missing-parent, cyclic, disabled, stale-generation, and oversized catalogs.
- Test all navigation paths, expand and collapse repair, empty trees, replacement, and rejected messages.
- Compare model, intents, projections, semantics, and diagnostics across both renderers and replay.
- Make sure that render and replay adapters contain no second traversal or repair implementation.
- Run focused package, dependency-direction, formatting, lint, evidence, and Cairn checks.

## Risks

- Existing APIs use different node identity types. Adapters must preserve compatibility without using position as identity.
- Browser and terminal focus behavior differs. Evidence must compare semantic focus facts, not focus API calls.
- Large trees need viewport projections. The reducer must not own physical scrolling or materialize unbounded data.
