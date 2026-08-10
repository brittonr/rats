# Agenda update model

<!-- r[impl agenda_update.inventory] -->
<!-- r[verify agenda_update.inventory.scenario] -->
<!-- r[impl agenda_update.policy] -->
<!-- r[verify agenda_update.policy.scenario] -->
<!-- r[impl agenda_update.promotion] -->
<!-- r[verify agenda_update.promotion.scenario] -->
<!-- r[impl agenda_update.verification] -->

## Ownership inventory

`AgendaModel` owns accepted dates, view mode, week policy, filter facts, stable selection, catalog generation, and load state.

The application owns clocks, data sources, storage, network access, payloads, capabilities, authorization, persistence, and effects.

`AgendaState` is a compatibility shell. It owns filter focus, scrolling, and one pending load request.

The renderer owns terminal geometry, clipping, text measurement, styles, hit maps, and physical input conversion.

The previous `ActionResult::NeedsRefresh` value did not identify a request, range, filter, or catalog generation.

The previous `selected_item` field stored a vector position. Filtering or replacement could attach that position to a different item.

## Update policy

Date, view, filter, and refresh messages return a bounded `AgendaLoadRequest`.

Each request includes a stable request identity, expected catalog generation, visible range, and immutable filter facts.

The model accepts a result only while its request and generation are current. A stale or malformed result preserves the catalog and selection.

Catalog validation checks item count, stable identity uniqueness, text bounds, tag bounds, date range, and time order.

Selection follows `AgendaItemId`. If replacement removes the identity, the model selects the nearest eligible projected item.

A failed or canceled request preserves accepted items. The load state records the result without partial catalog replacement.

Activation returns `AgendaIntent::ItemActivationProposed`. The application must resolve current payload and authority before an effect.

## Compatibility

`handle_action` converts the existing `Action` values into typed messages. It maps load intents to `ActionResult::NeedsRefresh`.

`AgendaState::refresh` is the synchronous shell for the existing `AgendaDataSource` trait. It returns source items through `AgendaMessage::ItemsLoaded`.

New applications can execute load intents asynchronously. They must return loaded, failed, or canceled messages to the model.

The model remains in `rat-agenda`. This local evidence does not establish Meteorite parity or calendar-provider support.

## Evidence

<!-- r[verify agenda_update.model.scenario] -->
<!-- r[verify agenda_update.reducer.scenario] -->
<!-- r[verify agenda_update.projection.scenario] -->
<!-- r[verify agenda_update.load_boundary.scenario] -->
<!-- r[verify agenda_update.selection_authority.scenario] -->
<!-- r[verify agenda_update.renderer_state.scenario] -->
<!-- r[verify agenda_update.compatibility.scenario] -->
<!-- r[verify agenda_update.boundary.scenario] -->
<!-- r[verify agenda_update.verification.scenario] -->

The pre-change command `./subwayrat/.cargo-check.sh test -p rat-agenda` passed 15 tests.

The post-change command `./subwayrat/.cargo-check.sh test -p rat-agenda` passed 25 tests.

The focused Clippy command passed with `--no-deps` and `-D warnings`. The full dependency lint found pre-existing Ratcore errors.

The `rat-showcase` workspace profile passed. It proves that the synchronous compatibility path compiles with the maintained showcase.

Focused checks cover bounded loading, malformed items, stale results, cancellation, stable selection, projection, and effect isolation.
