# Agenda Update Model Specification Delta

## Purpose

Defines a local agenda update model with declarative loading, stable selection, immutable projection, and explicit application authority.

## ADDED Requirements

### Requirement: Agenda ownership inventory

r[agenda_update.inventory] The system MUST inventory agenda dates, today, view mode, week start, filters, item catalogs, selection, load state, data sources, viewport, renderer, clock, and application authority before migration.

#### Scenario: Refresh ownership is explicit

r[agenda_update.inventory.scenario]
- GIVEN `AgendaState`, action results, the showcase, and data sources share refresh behavior
- WHEN the inventory classifies each field and branch
- THEN each operation MUST have one canonical owner, migration action, compatibility impact, and evidence plan.

### Requirement: Explicit agenda update policy

r[agenda_update.policy] The system MUST document visible range, stable selection, filtering, loading, request identity, generation, failure, cancellation, repair, invalidation, and compatibility policy.

#### Scenario: `NeedsRefresh` behavior is not selected implicitly

r[agenda_update.policy.scenario]
- GIVEN current actions return `NeedsRefresh` without request identity or range facts
- WHEN typed load policy is selected
- THEN tests and evidence MUST name each API, load-order, selection-repair, no-op, failure, and user-visible change.

### Requirement: Stable agenda model

r[agenda_update.model] The local model MUST use supplied today, explicit week-start policy, selected date, view mode, filter, stable selected item identity, atomic catalog generation, bounded load state, and validated item facts.

#### Scenario: Invalid catalog preserves accepted state

r[agenda_update.model.scenario]
- GIVEN a catalog has duplicate identities, malformed dates or times, excessive items or text, a mismatched request, or a stale generation
- WHEN validation runs
- THEN it MUST reject the catalog, preserve accepted items and selection, and return deterministic diagnostics without partial replacement.

### Requirement: Pure agenda reducer

r[agenda_update.reducer] The reducer MUST process typed date navigation, view, selection, filter, refresh, load result, failure, cancellation, and supplied-today messages through accepted, ignored, or rejected transitions.

#### Scenario: Navigation returns a load request

r[agenda_update.reducer.scenario]
- GIVEN date, view, filter, or refresh input requires new items
- WHEN update accepts the input
- THEN it MUST return a bounded request with range, filter, request identity, and generation and MUST NOT call a data source.

### Requirement: Immutable agenda projection

r[agenda_update.projection] A pure projection MUST derive visible range, grouped item order, stable selection, local position, filter, load state, eligible actions, diagnostics, invalidation, and semantic facts.

#### Scenario: Filtering does not use position as identity

r[agenda_update.projection.scenario]
- GIVEN filtering or replacement reorders, hides, removes, or restores items
- WHEN projection is built
- THEN valid selection MUST follow stable identity or documented repair policy and MUST NOT attach a durable selection to a vector position.

### Requirement: Agenda load boundary

r[agenda_update.load_boundary] Agenda data acquisition MUST use bounded generation-bound load intents and supplied loaded, failed, or canceled result messages while clocks, data sources, storage, and network access remain application-owned.

#### Scenario: Out-of-order result fails closed

r[agenda_update.load_boundary.scenario]
- GIVEN loads complete out of order, after cancellation, with malformed data, or for a stale generation
- WHEN a result returns
- THEN update MUST preserve the current catalog and selection and report a deterministic rejected or ignored result without partial mutation.

### Requirement: Agenda item authority

r[agenda_update.selection_authority] Item activation MUST return a stable identity proposal and MUST require the caller to resolve current payload, revision, capability, and authorization before any application or downstream command.

#### Scenario: Visible item is not effect authority

r[agenda_update.selection_authority.scenario]
- GIVEN an item is visible and selected in the agenda projection
- WHEN activation occurs
- THEN the model MUST return identity only and MUST NOT open, modify, persist, schedule, delete, or authorize that item.

### Requirement: Separate agenda renderer state

r[agenda_update.renderer_state] Terminal geometry, scrolling, clipping, text measurement, styles, hit maps, and physical input normalization MUST remain separate from agenda model state.

#### Scenario: Rendering cannot refresh or repair the model

r[agenda_update.renderer_state.scenario]
- GIVEN accepted agenda state enters rendering
- WHEN render, resize, or hit-map projection executes
- THEN it MUST NOT change dates, filters, items, selection, catalog generation, load state, or application data.

### Requirement: Agenda compatibility boundary

r[agenda_update.compatibility] The migration MUST provide a synchronous compatibility adapter for current `AgendaDataSource`, `AgendaState`, action, rendering, and showcase callers through typed load requests and results.

#### Scenario: Compatibility preserves effect ordering

r[agenda_update.compatibility.scenario]
- GIVEN an existing synchronous data source handles an accepted load request
- WHEN the adapter executes it
- THEN the adapter MUST return one typed result through update before projection and MUST preserve failures without direct out-of-band mutation.

### Requirement: Bounded agenda promotion

r[agenda_update.promotion] The first agenda update model MUST remain in `rat-agenda` until another maintained consumer and a follow-up Cairn justify Ratcore promotion.

#### Scenario: Local update is not provider parity

r[agenda_update.promotion.scenario]
- GIVEN local reducer and compatibility tests pass
- WHEN shared status is evaluated
- THEN the system MUST NOT claim Meteorite agenda parity, calendar-provider integration, or a Ratcore agenda family.

### Requirement: Agenda framework and authority boundary

r[agenda_update.boundary] The pure model MUST have no clock, data source, Ratatui, geometry, callback, executor, I/O, persistence, or application authorization dependency.

#### Scenario: Intent cannot acquire data or execute effects

r[agenda_update.boundary.scenario]
- GIVEN update returns a load or activation intent
- WHEN the caller receives it
- THEN the caller MUST supply current authority and mechanism support, and the model MUST NOT read data or execute the effect.

### Requirement: Agenda update verification

r[agenda_update.verification] The migration MUST publish inventory, policy, model, reducer, projection, load, authority, renderer, compatibility, promotion, lint, and dependency evidence.

#### Scenario: Successful loading does not prove separation

r[agenda_update.verification.scenario]
- GIVEN synchronous load and rendering tests pass
- WHEN completion is evaluated
- THEN the change MUST remain incomplete if model state still calls a data source or rendering can repair accepted agenda state.
