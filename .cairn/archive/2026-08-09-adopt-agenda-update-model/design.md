## Context

`AgendaState` stores view mode, selected date, today, loaded items, selected item index, filter, filter visibility, scroll offset, and week-start policy.

Its `refresh` method calls an `AgendaDataSource`. Actions return `Handled`, `NeedsRefresh`, or `Noop`. The showcase interprets `NeedsRefresh` and calls the source.

## Decisions

### 1. Keep the model local

**Choice:** The update model remains in `rat-agenda`. Ratcore promotion requires another maintained consumer and a separate Cairn.

**Rationale:** One terminal widget does not prove a shared agenda component or provider contract.

### 2. Separate supplied facts from loaded snapshots

**Choice:** The caller supplies today, week-start policy, and item snapshots. The model stores selected date, view mode, filter, accepted catalog generation, and load state.

The model does not read a clock or call a data source.

**Rationale:** Time and data acquisition belong to the application shell.

### 3. Select items by stable identity

**Choice:** The model stores an optional `AgendaItemId`, not a durable vector index.

Projection can report a local row position. Catalog replacement preserves a valid identity or applies documented nearest eligible or empty selection policy.

**Rationale:** Filtering and loading can reorder items without changing item identity.

### 4. Return declarative load requests

**Choice:** Date, view, filter, and refresh messages can return `LoadRequested` with range, filter facts, request identity, and expected generation.

The application executes the load. It returns `ItemsLoaded`, `LoadFailed`, or `LoadCanceled` through typed messages.

**Rationale:** `NeedsRefresh` does not contain enough facts to validate delayed or failed work.

### 5. Validate snapshots atomically

**Choice:** Loaded items require stable unique identities, bounded count and text, valid dates and times, request identity, and expected generation.

Invalid or stale results preserve the accepted catalog and selection. Failure changes only explicit load status and diagnostics.

**Rationale:** Partial loads and stale results can display unrelated or unauthorized items.

### 6. Use typed transitions and invalidation

**Choice:** Update reports accepted, ignored, or rejected state, typed intents, diagnostics, and redraw or load invalidation.

Repeated selection at a boundary is ignored. Invalid dates, stale results, duplicate identities, and mismatched requests are rejected.

**Rationale:** Typed outcomes replace implicit boolean and refresh conventions.

### 7. Project agenda meaning once

**Choice:** Projection derives visible range, grouped items, stable selection, row positions, filter state, load state, eligible actions, and semantic facts.

Renderer code owns terminal geometry, clipping, scrolling, style, and key normalization.

**Rationale:** Drawing and semantics must use one accepted item order and selection.

### 8. Keep item and effect authority outside

**Choice:** Item activation returns a stable identity proposal. The application resolves current payload, revision, capability, and authorization before any command.

The model cannot modify, persist, open, schedule, or delete an agenda item.

**Rationale:** Display interaction does not grant application authority.

### 9. Preserve current callers through an adapter

**Choice:** A synchronous compatibility adapter can execute the existing `AgendaDataSource` after update returns a load request. It then sends a typed result message.

The old `ActionResult` can map from typed transitions during migration. New code uses typed messages and outcomes.

**Rationale:** Compatibility must preserve behavior without keeping data acquisition inside model state.

## Validation Strategy

- Test day, week, month, view, filter, selection, refresh, and supplied-today messages.
- Test request identity, generation, duplicate items, malformed snapshots, failure, cancellation, and stale results.
- Test identity-based selection repair after filter, reorder, removal, and empty results.
- Prove that the model reads no clock or data source and performs no application effect.
- Run focused formatting, tests, lint, showcase checks, dependency checks, and Cairn gates.

## Risks

- Existing consumers can depend on direct public item mutation.
- Stable selection can differ from the current clamped index after reordering.
- A synchronous adapter can hide result ordering if tests do not include request identities.
