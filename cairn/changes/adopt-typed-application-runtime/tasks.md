## Phase 1: Contract and baseline

- [ ] [serial] r[application_runtime.source_adoption] Record the reviewed Iced book and `ratatui-elm` revisions, licenses, useful concepts, rejected coupling, and the no-direct-dependency decision.
- [ ] [serial] r[application_runtime.typed_update] Define the typed message/update/view/effect/diagnostic/invalidation convention and map existing workspace-shell output and Dioxus typed intents to it without introducing a universal Ratcore runtime trait.
- [ ] [parallel] r[application_runtime.subwayrat_runtime] Inventory `rat-showcase` physical input, resize, tick, animation, export, mouse-capture, setup, cleanup, and failure paths; record the pre-change draw/tick behavior.
- [ ] [parallel] r[application_runtime.typed_update.scenario] Add a small pure application transition fixture proving accepted, rejected, and no-op messages without terminal or async setup.

## Phase 2: Subwayrat runtime pilot

- [ ] [serial] r[application_runtime.subwayrat_runtime] Introduce one typed app-shell message boundary for normalized input, resize, timer, subscription item, and effect completion while keeping Crossterm types and terminal handles in the shell.
- [ ] [serial] r[application_runtime.lifecycle_guard] Add an idempotent acquisition/cleanup guard for raw mode, alternate screen, cursor, and mouse capture that preserves the primary run error and reports cleanup errors.
- [ ] [parallel] r[application_runtime.lifecycle_guard.scenario] Add positive and negative guard tests or a command-recorder harness for partial setup, normal return, draw/event error, duplicate cleanup, and panic restoration where practical.
- [ ] [serial] r[application_runtime.effect_execution] Add stable effect/subscription identities and typed completion, failure, source-closure, replacement, cancellation, and quit behavior for the bounded pilot.
- [ ] [parallel] r[application_runtime.effect_execution.scenario] Test task completion ordering, keyed replacement, cancellation, channel/source closure, backpressure behavior, and shutdown without out-of-band domain mutation.
- [ ] [serial] r[application_runtime.invalidation] Replace unconditional redraw with no-op, immediate, and animation/timer invalidation while preserving explicit elapsed animation input and resize redraw.
- [ ] [parallel] r[application_runtime.invalidation.scenario] Prove ignored input does not draw, accepted state change draws, resize always refreshes, active animation schedules another frame, and idle animation stops scheduling.

## Phase 3: Renderer boundary and evidence

- [ ] [parallel] r[application_runtime.renderer_boundary] Verify Meteorite continues to emit typed intents into shared reducers without depending on the Subwayrat executor or exposing Dioxus handles to Ratcore; use the focused `adapt-dioxus-command-model-binding` evidence when available rather than duplicating its hook or command-palette scope.
- [ ] [parallel] r[application_runtime.renderer_boundary.scenario] Replay one shared semantic transition through Subwayrat and Meteorite adapters and compare accepted state/effect/diagnostic outcomes rather than event-loop internals.
- [ ] [serial] r[application_runtime.verification] Update lifecycle, showcase-shell, invariant, and parity evidence; run focused formatting, tests, `rat-showcase`, `ratcore`, hygiene/quality checks, dependency-direction searches, and Cairn validation/gates; record blockers without weakening lint failures.