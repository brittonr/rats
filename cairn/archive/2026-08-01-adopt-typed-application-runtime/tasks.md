## Phase 1: Contract and baseline

- [x] [serial] r[application_runtime.source_adoption] Record the reviewed Iced book and `ratatui-elm` revisions, licenses, useful concepts, rejected coupling, and the no-direct-dependency decision.
- [x] [serial] r[application_runtime.typed_update] Define the typed message/update/view/effect/diagnostic/invalidation convention and map existing workspace-shell output and Dioxus typed intents to it without introducing a universal Ratcore runtime trait.
- [x] [parallel] r[application_runtime.subwayrat_runtime] Inventory `rat-showcase` physical input, resize, tick, animation, export, mouse-capture, setup, cleanup, and failure paths; record the pre-change draw/tick behavior.
- [x] [parallel] r[application_runtime.typed_update.scenario] Add a small pure application transition fixture proving accepted, rejected, and no-op messages without terminal or async setup.

## Phase 2: Subwayrat runtime pilot

- [x] [serial] r[application_runtime.subwayrat_runtime] Introduce one typed app-shell message boundary for normalized input, resize, timer, subscription item, and effect completion while keeping Crossterm types and terminal handles in the shell.
- [x] [serial] r[application_runtime.lifecycle_guard] Add an idempotent acquisition/cleanup guard for raw mode, alternate screen, cursor, and mouse capture that preserves the primary run error and reports cleanup errors.
- [x] [parallel] r[application_runtime.lifecycle_guard.scenario] Add positive and negative guard tests or a command-recorder harness for partial setup, normal return, draw/event error, duplicate cleanup, and panic restoration where practical.
- [x] [serial] r[application_runtime.effect_execution] Add stable effect/subscription identities and typed completion, failure, source-closure, replacement, cancellation, and quit behavior for the bounded pilot.
- [x] [parallel] r[application_runtime.effect_execution.scenario] Test task completion ordering, keyed replacement, cancellation, channel/source closure, backpressure behavior, and shutdown without out-of-band domain mutation.
- [x] [serial] r[application_runtime.invalidation] Replace unconditional redraw with no-op, immediate, and animation/timer invalidation while preserving explicit elapsed animation input and resize redraw.
- [x] [parallel] r[application_runtime.invalidation.scenario] Prove ignored input does not draw, accepted state change draws, resize always refreshes, active animation schedules another frame, and idle animation stops scheduling.

## Phase 3: Renderer boundary and evidence

- [x] [parallel] r[application_runtime.renderer_boundary] Verify Meteorite continues to emit typed intents into shared reducers without depending on the Subwayrat executor or exposing Dioxus handles to Ratcore; use the focused `adapt-dioxus-command-model-binding` evidence when available rather than duplicating its hook or command-palette scope.
- [x] [parallel] r[application_runtime.renderer_boundary.scenario] Replay one shared semantic transition through Subwayrat and Meteorite adapters and compare accepted state/effect/diagnostic outcomes rather than event-loop internals.
- [x] [serial] r[application_runtime.verification] Update lifecycle, showcase-shell, invariant, and parity evidence; run focused formatting, tests, `rat-showcase`, `ratcore`, hygiene/quality checks, dependency-direction searches, and Cairn validation/gates; record blockers without weakening lint failures.

## Closeout evidence

- Baseline `cargo test -p rat-showcase` passed 25 unit tests and 3 export integration tests; `./tools/check-workspace.sh rat-showcase` and `./tools/check-workspace.sh ratcore` passed before implementation.
- Post-change formatting, 48 `rat-showcase` unit tests, 3 export tests, 159 `rat-widgets` unit tests, strict no-dependency Clippy for both touched packages, `metadata`, `rat-showcase`, `ratcore`, `hygiene`, and `subwayrat/check-application-runtime-boundaries.sh` passed.
- Shared workspace-shell replay evidence continues to validate checked-in Subwayrat and Meteorite projections from the same accepted Ratcore state/effect/diagnostic history; the Dioxus command-model binding remains executor-owned by Meteorite.
- Root quality was run and failed closed on 113 unbaselined stable IDs in pre-existing Ratcore files outside this pilot. No Octet baseline entry or lint policy was weakened.
- Cairn proposal, design, tasks, and strict validation commands were attempted; each is blocked because `cairn-policy/generated/cairn-policy.json` is absent. Local change structure and requirement references are complete.
