## Phase 1: Pure interaction state

- [x] [serial] r[terminal_ide_kit.showcase.interaction_state] Add pure Terminal IDE showcase state and reducer actions for focus, tree navigation, preview visibility, command selection, and task status.
- [x] [serial] r[terminal_ide_kit.showcase.interaction_state] Add positive and negative reducer tests for valid transitions and disabled command handling.

## Phase 2: Showcase key/render wiring

- [x] [serial] r[terminal_ide_kit.showcase.interaction_state.scenario] Wire `Terminal IDE` tab keys through the reducer.
- [x] [serial] r[terminal_ide_kit.showcase.interaction_state.scenario] Render selected file, preview visibility, selected command, focus, and task status from the interaction state.

## Phase 3: Verification

- [x] [serial] r[terminal_ide_kit.showcase.interaction_state.scenario] Run focused rat-showcase validation and Cairn validation.
- [x] [serial] [depends:verification] Sync and archive the Cairn change after validation passes.
