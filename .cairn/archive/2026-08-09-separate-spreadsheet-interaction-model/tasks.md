## Phase 1: Inventory and baseline

- [x] [serial] r[spreadsheet_interaction.inventory] Inventory domain, interaction, renderer, callback, clipboard, formula, validation, history, and application owners.
- [x] [parallel] r[spreadsheet_interaction.inventory.scenario] Classify every `SpreadsheetState` field and action branch with one owner, migration action, compatibility impact, and evidence plan.
- [x] [serial] r[spreadsheet_interaction.policy] Define transition, revision, proposal, validation, clipboard, undo, repair, invalidation, and compatibility policy.
- [x] [parallel] r[spreadsheet_interaction.policy.scenario] Capture current behavior and name each intentional API, callback-order, no-op, or visible change.

## Phase 2: Local interaction core

- [x] [serial] r[spreadsheet_interaction.model] Add revision-bound cursor, selection, edit draft, pending proposal, and bounded interaction policy state with typed coordinates.
- [x] [parallel] r[spreadsheet_interaction.model.scenario] Test valid state, invalid ranges, stale revisions, missing targets, and bounded drafts.
- [x] [serial] r[spreadsheet_interaction.reducer] Add typed navigation, selection, edit, formula-bar, clipboard, delete, paste, undo, and result messages.
- [x] [parallel] r[spreadsheet_interaction.reducer.scenario] Test accepted, ignored, rejected, proposal, result, cancellation, validation, and stale transitions.
- [x] [serial] r[spreadsheet_interaction.projection] Add immutable cursor, selection, edit, action, pending, formula-bar, diagnostic, and invalidation projections.
- [x] [parallel] r[spreadsheet_interaction.projection.scenario] Test deterministic projection from accepted domain and interaction state without rendering.

## Phase 3: Authority and renderer separation

- [x] [serial] r[spreadsheet_interaction.domain_authority] Route commit, delete, paste, undo, validation, and formula proposals through atomic domain validation and typed result messages.
- [x] [parallel] r[spreadsheet_interaction.domain_authority.scenario] Prove rejected or stale proposals leave grid, dependencies, history, and interaction state unchanged.
- [x] [serial] r[spreadsheet_interaction.renderer_state] Move geometry, hit maps, visible measurements, style callbacks, and renderer scrolling outside semantic interaction state.
- [x] [parallel] r[spreadsheet_interaction.renderer_state.scenario] Prove render and resize projection cannot mutate grid, cursor, selection, edit draft, history, or pending proposals.
- [x] [serial] r[spreadsheet_interaction.clipboard_boundary] Return typed clipboard requests and consume supplied clipboard results without direct system clipboard access.
- [x] [parallel] r[spreadsheet_interaction.clipboard_boundary.scenario] Test permission failure, malformed content, size bounds, stale results, and local compatibility clipboard behavior.

## Phase 4: Compatibility and promotion boundary

- [x] [serial] r[spreadsheet_interaction.compatibility] Add a documented compatibility path for `SpreadsheetState`, `handle_action`, showcase input, and current formula and validation callers.
- [x] [parallel] r[spreadsheet_interaction.compatibility.scenario] Prove valid behavior remains equivalent while typed outcomes replace boolean-only ambiguity.
- [x] [parallel] r[spreadsheet_interaction.promotion] Keep the reducer local until another maintained consumer and a follow-up Cairn justify Ratcore promotion.
- [x] [parallel] r[spreadsheet_interaction.promotion.scenario] Record that local replay and purity do not establish cross-renderer spreadsheet parity.

## Phase 5: Boundary and evidence

- [x] [parallel] r[spreadsheet_interaction.boundary] Prove the pure model has no Ratatui, callback, physical geometry, system clipboard, executor, I/O, persistence, or application authority dependency.
- [x] [parallel] r[spreadsheet_interaction.boundary.scenario] Prove that an interaction proposal cannot bypass current domain validation or authorize an external effect.
- [x] [serial] r[spreadsheet_interaction.verification] Publish inventory and evidence. Run focused formatting, tests, lint, showcase, dependency, address-boundary, and Cairn checks.
