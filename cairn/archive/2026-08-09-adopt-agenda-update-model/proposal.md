## Why

`AgendaState` combines navigation, selected item position, filter state, loaded items, today, scrolling, and a data-source refresh method. `handle_action` returns `NeedsRefresh`, and the showcase performs the data-source call immediately.

This shape hides the load request, result generation, failure behavior, selection repair, and invalidation reason. Position-based selection can also move to a different item after filtering or replacement.

A local Elm-style update model can return declarative load intents and consume typed results. The application remains the data and effect owner.

## What Changes

- Inventory agenda model, item catalog, filter, date range, selection, load, viewport, renderer, clock, and application owners.
- Define a local agenda model with supplied today, selected date, view mode, filter, stable selected item identity, catalog generation, and load state.
- Add typed messages for date navigation, view changes, item movement, direct selection, filter changes, refresh, load result, load failure, cancellation, and supplied-today replacement.
- Return bounded generation-bound load requests as typed intents instead of calling `AgendaDataSource` from model state.
- Validate item snapshots atomically and repair selection by stable identity under documented policy.
- Add accepted, ignored, and rejected transitions with diagnostics and logical invalidation.
- Add immutable day, week, month, item, filter, selection, load, and semantic projections.
- Provide compatibility adapters for current `AgendaState`, `handle_action`, data sources, rendering, and showcase behavior.

## Out of Scope

- Ratcore promotion, Meteorite agenda parity, scheduling services, recurrence, reminders, time zones, locale data, persistence, and calendar-provider integration.
- Reading the system clock, filesystem, network, database, or process from the pure model.
- Authorizing item changes, opening source files, or executing downstream calendar commands.
- Ratatui layout, physical key mapping, scroll geometry, text measurement, and styling.
- A universal collection-loading or application runtime trait.

## Impact

- **Files**: `rat-agenda` state, action, types, filter, render, tests, showcase adapter, and evidence documentation.
- **Dependencies**: no executor, clock, storage, network, renderer, or async dependency enters the update model.
- **Compatibility**: current data sources can run through a synchronous shell adapter, but accepted state no longer calls them directly.
- **Coordination**: use application-runtime, validated-date, viewport, reusable-effect, and downstream-authority contracts.
- **Testing**: range requests, generations, failures, cancellation, identity repair, filtering, projections, compatibility, lint, and Cairn gates.
