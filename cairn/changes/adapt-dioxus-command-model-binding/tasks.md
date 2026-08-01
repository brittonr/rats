## Phase 1: Source decision and behavioral baseline

- [ ] [serial] r[dioxus_command_model.source_adoption] Publish the reviewed `dioxus_tea` version/revision, Dioxus resolution, license metadata, test/Clippy result, adopted read/dispatch and test ideas, rejected trait/bounds/coroutine behavior, initialization limitation, and no-copy/no-direct-dependency decision.
- [ ] [serial] r[dioxus_command_model.command_palette.policy] Inventory current production and replay command-palette filtering, movement, open/reset, active-row, cancellation, enabled/disabled, selection/close, empty-result, and candidate-change behavior; choose and document explicit shared or configured policies before migration.
- [ ] [parallel] r[dioxus_command_model.command_palette.policy] Capture baseline pure tests and fixture hashes for behavior that will remain stable, and name every intended user-visible or snapshot change instead of updating evidence implicitly.
- [ ] [parallel] r[dioxus_command_model.binding] Specify the minimal hook/handle and adapter-transition API with explicit initialization, read-only model access, synchronous dispatch, accepted/preserved commits, typed output, and no universal Ratcore trait.

## Phase 2: Pure command-palette production model

- [ ] [serial] r[dioxus_command_model.pure_reducer] Add the production Ratcore command-palette model, messages, policy inputs, outputs, and diagnostics without Dioxus or renderer dependencies.
- [ ] [serial] r[dioxus_command_model.command_palette] Integrate stable action IDs, shared fuzzy scoring, action projection enablement, open/reset, query, movement, hover/active repair, activation, cancellation, empty results, and candidate replacement into the pure reducer.
- [ ] [parallel] r[dioxus_command_model.pure_reducer.scenario] Add ordinary Rust tests proving accepted and preserved state, deterministic outputs/diagnostics, no ambient effects, and stable transition ordering.
- [ ] [parallel] r[dioxus_command_model.command_palette.scenario] Add positive and negative tests for wrapping/clamping/rejection policy, exact and fuzzy matches, disabled and stale actions, duplicate or empty IDs, removed/reordered candidates, empty results, cancellation, and activation by stable ID.

## Phase 3: Dioxus binding and component pilot

- [ ] [serial] r[dioxus_command_model.binding] Implement the minimal Rats-owned binding in `met-hooks` without `dioxus-tea`, an unbounded channel, automatic context registration, arbitrary external writes, or effect execution.
- [ ] [parallel] r[dioxus_command_model.binding.scenario] Test explicit initialization and synchronous ordering: update runs once, an accepted model is committed before output handling, and sequential dispatch observes the prior accepted transition.
- [ ] [parallel] r[dioxus_command_model.binding.rejected] Test that rejected/no-op transitions preserve the accepted model, avoid unnecessary reactive writes, and return diagnostics without requiring model-wide `Default`, `Clone`, or `PartialEq` bounds unless Dioxus proves a narrower implementation need.
- [ ] [parallel] r[dioxus_command_model.boundary.scenario] Test output/effect routing after dispatch, unsupported reentrant dispatch behavior, optional explicit context use, and the absence of hidden task or executor ownership.
- [ ] [serial] r[dioxus_command_model.component_boundary] Adapt `met-command-palette` to the binding and production reducer while preserving controlled `open`, item construction or documented migration, `on_select`, `on_close`, focus/DOM ownership, and renderer-only presentation metadata.
- [ ] [parallel] r[dioxus_command_model.component_boundary.scenario] Add adapter tests for DOM key/pointer-to-message conversion and reducer-output-to-callback mapping, including disabled, stale, cancel, close, and changing-result cases.

## Phase 4: Replay convergence and verification

- [ ] [serial] r[dioxus_command_model.replay_convergence] Refactor `CommandPaletteReplayTarget` to wrap the production model/reducer while retaining only replay focus, bounds, step diagnostics, assertion, and snapshot adapter responsibilities.
- [ ] [parallel] r[dioxus_command_model.replay_convergence.scenario] Replay equivalent logical sequences through production and replay adapters and compare authoritative model state, selected/cancelled output, diagnostics, and regenerated BLAKE3 evidence where documented policy changed bytes.
- [ ] [parallel] r[dioxus_command_model.boundary] Add metadata/static dependency checks proving Ratcore remains free of Dioxus/Meteorite and the workspace adds no `dioxus-tea` or binding-owned async/channel dependency.
- [ ] [serial] r[dioxus_command_model.promotion] Record which later candidates remain unmigrated and require a follow-up Cairn; do not represent command-palette acceptance as a universal state framework or async runtime.
- [ ] [serial] r[dioxus_command_model.verification] Update interaction-replay and binding evidence; run focused formatting, `ratcore`, `met-hooks`, `met-command-palette`, `met-showcase`, metadata, hygiene/quality, dependency-direction, and Cairn validation/gates; record blockers without weakening lint failures or compatibility assertions.
