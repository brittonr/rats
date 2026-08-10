## Phase 1: Inventory and policy

- [x] [serial] r[agenda_update.inventory] Inventory agenda facts, items, dates, filters, selection, loading, data sources, viewport, renderer, clock, and application authority.
- [x] [parallel] r[agenda_update.inventory.scenario] Classify every `AgendaState` field, action result, refresh call, render dependency, and showcase adapter branch.
- [x] [serial] r[agenda_update.policy] Define range, stable selection, filtering, loading, request identity, generation, failure, cancellation, repair, invalidation, and compatibility policy.
- [x] [parallel] r[agenda_update.policy.scenario] Capture current behavior and name each intentional API, selection-repair, load-order, no-op, or visible change.

## Phase 2: Local agenda update model

- [x] [serial] r[agenda_update.model] Add supplied today, view mode, selected date, filter, stable selected identity, catalog generation, load state, and bounds.
- [x] [parallel] r[agenda_update.model.scenario] Test valid initialization, date limits, duplicate identities, item bounds, invalid snapshots, and stale generations.
- [x] [serial] r[agenda_update.reducer] Add typed navigation, view, selection, filter, refresh, load result, failure, cancellation, and supplied-today messages.
- [x] [parallel] r[agenda_update.reducer.scenario] Test accepted, ignored, rejected, load-request, stale-result, failure, cancellation, and repair transitions.
- [x] [serial] r[agenda_update.projection] Add immutable range, grouped-item, selection, filter, load, action, semantic, diagnostic, and invalidation projections.
- [x] [parallel] r[agenda_update.projection.scenario] Test day, week, month, filtered, reordered, empty, failed, and loading projections.

## Phase 3: Load and authority boundaries

- [x] [serial] r[agenda_update.load_boundary] Replace model-owned refresh with bounded generation-bound load intents and typed loaded, failed, or canceled result messages.
- [x] [parallel] r[agenda_update.load_boundary.scenario] Test duplicate, malformed, oversized, stale, canceled, and out-of-order results without partial catalog mutation.
- [x] [serial] r[agenda_update.selection_authority] Return stable item activation proposals and require caller payload, revision, capability, and authorization checks.
- [x] [parallel] r[agenda_update.selection_authority.scenario] Prove missing, stale, filtered, or unauthorized items cannot execute application or downstream commands.
- [x] [serial] r[agenda_update.renderer_state] Keep geometry, scrolling, clipping, text measurement, styles, hit maps, and physical input outside the model.
- [x] [parallel] r[agenda_update.renderer_state.scenario] Prove render and resize cannot change dates, filters, items, selection, generation, or load state.

## Phase 4: Compatibility and promotion boundary

- [x] [serial] r[agenda_update.compatibility] Add a synchronous adapter for current `AgendaDataSource`, `AgendaState`, actions, rendering, and showcase callers.
- [x] [parallel] r[agenda_update.compatibility.scenario] Prove valid behavior remains equivalent while refresh execution returns through typed result messages.
- [x] [parallel] r[agenda_update.promotion] Keep the model local until another maintained consumer and a follow-up Cairn justify Ratcore promotion.
- [x] [parallel] r[agenda_update.promotion.scenario] Record that local update tests do not establish cross-renderer agenda parity or provider support.

## Phase 5: Boundary and evidence

- [x] [parallel] r[agenda_update.boundary] Prove the model has no clock, data source, Ratatui, geometry, callback, executor, I/O, persistence, or application authority dependency.
- [x] [parallel] r[agenda_update.boundary.scenario] Prove that load and activation intents cannot read data or authorize external effects.
- [x] [serial] r[agenda_update.verification] Publish inventory and evidence. Run focused formatting, tests, lint, showcase, dependency, authority, and Cairn checks.
