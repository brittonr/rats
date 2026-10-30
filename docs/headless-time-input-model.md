# Headless time-input model

<!-- r[impl time_input_model.inventory] -->
<!-- r[verify time_input_model.inventory.scenario] -->
<!-- r[impl time_input_model.policy] -->
<!-- r[verify time_input_model.policy.scenario] -->
<!-- r[impl time_input_model.verification] -->

## Pilot inventory

The pilot contains `rat-datepicker::TimeInput` and `met-datepicker::TimeInput`.

The shared model owns accepted time, bounded drafts, stable field roles, generation, active field, and candidate policy.

The terminal adapter owns physical keys, terminal geometry, highlighting, and immediate compatibility commits.

The browser adapter owns native number controls, DOM focus, event values, controlled properties, and callback execution.

The application owns validation beyond clock bounds, authorization, persistence, scheduling, and downstream effects.

Calendar dates, ranges, durations, locale data, time zones, recurrence, and seconds remain outside this pilot.

## Shared policy

Each draft contains zero, one, or two ASCII digits. Oversized or nonnumeric drafts fail without state changes.

An out-of-range numeric draft remains visible for correction. It cannot change the accepted `ClockTime`.

`Hour` and `Minute` are stable semantic roles. The projection does not use renderer field indexes as identity.

Terminal digit entry uses a two-digit sequence. Complete hour entry requests minute focus without executing a focus API.

A move past the first or last field is ignored without clearing an unfinished terminal digit sequence. The next digit still completes the same two-digit draft.

Increment and decrement wrap hours in `0..=23`. They wrap minutes in `0..=59`.

A valid candidate returns `TimeChangeProposed`. Only `Commit` or a newer controlled replacement changes accepted time.

Cancel restores both drafts from accepted time. A stale generation preserves accepted time, drafts, focus, and policy.

## Adapter order

The terminal adapter dispatches a semantic message first. Then it commits a valid proposal through a separate `Commit` message.

The browser adapter dispatches a draft message first. Then it stores accepted draft state and calls the renderer-owned callback.

The browser model waits for a newer controlled property before accepted time changes. Rejected input produces no callback or commit.

Both adapters use `project_time_input` for labels, roles, validity, active state, relationships, and actions.

The Iced adapter `iced-widgets::time_input` maps unmodified digits, Up, Down, Left, Right, Enter, and Escape to shared messages at the current generation. Its view carries the generation it observed with every pointer event, draws step controls only on the active field, and draws the commit control only while the projection lists the commit action. A valid candidate is proposed and waits for the caller's `Commit`. `Tab` is not mapped, so leaving the control belongs to the application's focus traversal.

## Boundary

<!-- r[verify time_input_model.model.scenario] -->
<!-- r[verify time_input_model.reducer.scenario] -->
<!-- r[verify time_input_model.projection.scenario] -->
<!-- r[verify time_input_model.adapters.scenario] -->
<!-- r[verify time_input_model.component_boundary.scenario] -->
<!-- r[verify time_input_model.boundary.scenario] -->
<!-- r[verify time_input_model.verification.scenario] -->

Ratcore imports no renderer, callback, clock, locale, time-zone, executor, I/O, persistence, or application-authority type.

The pre-change package command passed 16 Subwayrat tests and two Meteorite tests.

The post-change command passed 16 Subwayrat tests and five Meteorite tests. Ratcore also passed its 552 library tests.

Focused Clippy passed for Ratcore and both adapters with `--no-deps` and `-D warnings`.

The headless profile stopped on a pre-existing format difference in `meteorite/crates/met-widgets/src/tabs.rs`. The changed files passed format checks. The downstream-authority profile and dependency inspection passed.
