## Phase 1: Baseline and contracts

- [x] [serial] r[showcase_shell.thin_entrypoint] Inventory current `rat-showcase/src/main.rs` responsibilities and classify them into entrypoint, CLI, terminal lifecycle, app loop, tab-local state, rendering, and export ownership.
- [x] [serial] r[showcase_shell.tab_feature_modules] Define the smallest tab module contract needed for tab identity, state construction, action handling, rendering, help metadata, and optional export contribution.
- [x] [parallel] r[showcase_shell.shell_negative_routes] Add positive and negative tests for valid tab routing, unknown tab IDs, unsupported tab actions, disabled actions, and missing export contributors.

## Phase 2: Extraction

- [x] [serial] r[showcase_shell.thin_entrypoint.scenario] Move CLI parsing, help dispatch, terminal setup/teardown, and event-loop wiring out of `main.rs` while keeping the entrypoint as the only process shell.
- [x] [serial] r[showcase_shell.tab_feature_modules.scenario] Move high-volume demo tabs into `tabs/*` modules with tab-local state/reducer/render/export seams.
- [x] [parallel] r[showcase_shell.export_registry_order] Extract Typst export assembly into a deterministic registry that preserves current headings, fixture IDs, parity facts, and tab ordering.

## Phase 3: Verification

- [x] [serial] r[showcase_shell.export_registry_order.scenario] Compare baseline and post-extraction CLI help, tab list, keybinding hints, and Typst export output.
- [x] [parallel] r[showcase_shell.shell_negative_routes.scenario] Verify invalid routes return deterministic no-op or diagnostic results and leave selected tab state unchanged.
- [x] [serial] [depends:verification] Run focused `rat-showcase` validation, relevant formatting checks for touched modules, and Cairn validation/gates for `finish-rat-showcase-shell-extraction`.
