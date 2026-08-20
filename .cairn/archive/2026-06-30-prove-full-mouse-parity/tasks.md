## Phase 1: Replay fixtures

- [x] [serial] r[interaction_replay.pointer_mouse_fixtures] Add renderer-neutral mouse replay fixture groups covering click, double-click, context/nonprimary, hover, wheel, drag/capture/release/cancel, selection modifiers, out-of-bounds, disabled, stale, and unsupported cases.
- [x] [parallel] r[interaction_replay.pointer_mouse_fixtures.scenario] Add positive scripts that verify accepted state for representative chrome, docking, spreadsheet/table/tree, command palette, overlay, and workspace-shell surfaces.
- [x] [parallel] r[interaction_replay.pointer_mouse_fixtures.invalid] Add negative scripts that verify deterministic diagnostics and unchanged accepted state for stale captures, disabled regions, unsupported events, missing drag starts, and impossible geometry.
- [x] [serial] r[interaction_replay.pointer_renderer_snapshot_artifacts] Generate deterministic renderer snapshot artifacts or route summaries for DOM and TUI projections where the replay surface has renderer evidence.

## Phase 2: Parity matrix and docs

- [x] [serial] r[renderer_parity_matrix.full_mouse_support_matrix] Publish a full mouse support parity matrix with event taxonomy, renderer adapters, high-interaction surfaces, evidence links, unsupported reasons, diagnostics, smoke status, and next actions.
- [x] [parallel] r[renderer_parity_matrix.full_mouse_support_matrix.scenario] Add matrix validation for missing evidence, duplicate capability IDs, complete statuses without proof, unsupported statuses without reasons, and missing next actions.
- [x] [serial] r[workspace_validation.full_mouse_support_profile] Add or update workspace validation documentation/profile rows for ratcore pointer tests, renderer adapter tests, replay fixtures, browser smoke, terminal smoke, docking checks, and Cairn gates.

## Phase 3: Boundary smoke evidence

- [x] [serial] r[subwayrat_web_renderer.mouse_smoke_evidence] Extend Subwayrat web smoke evidence with representative click, double-click, movement/hover, context/nonprimary, wheel or unsupported-wheel, drag/capture, and diagnostic event sequences.
- [x] [parallel] r[subwayrat_web_renderer.mouse_smoke_evidence.scenario] Add headless browser or maintained fallback checks that assert shared route outcomes and visible diagnostics.
- [x] [serial] r[interaction_replay.full_mouse_support_status] Update desktop capability docs to answer whether full mouse support is complete, partial, blocked, or intentionally divergent based on the parity matrix.

## Phase 4: Validation

- [x] [serial] [depends:complete-pointer-event-taxonomy] Verify replay fixtures use the completed shared pointer taxonomy.
- [x] [serial] [depends:wire-full-mouse-renderer-adapters] Verify replay and smoke tests cover the wired renderer adapters.
- [x] [serial] [depends:verification] Run focused ratcore, docking, Subwayrat web, Meteorite widget, replay, hygiene/quality if relevant, and Cairn validation/gates for `prove-full-mouse-parity`.
