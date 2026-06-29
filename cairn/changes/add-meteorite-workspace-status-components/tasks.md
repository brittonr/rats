## Phase 1: View model and components

- [x] [serial] r[workspace_shell_components.meteorite.view_model] Define the Meteorite workspace shell view model over shared workspace, tab, pane, task status, action, and diagnostic data.
- [x] [serial] r[workspace_shell_components.meteorite.status_sidebar] Implement status sidebar, workspace summary, tab row, pane card, and task status badge components from the view model.
- [x] [parallel] r[workspace_shell_components.meteorite.diagnostics] Add diagnostic rendering for missing adapters, stale IDs, restore failures, unsupported status providers, and disabled actions.

## Phase 2: Interaction projection

- [x] [serial] r[workspace_shell_components.meteorite.mouse_first_interactions] Wire click focus, tab selection, context-menu command selection, and split-control callbacks to typed workspace shell intents.
- [x] [parallel] r[workspace_shell_components.meteorite.action_registry_surfaces] Render command labels, shortcuts, enabled state, and disabled diagnostics from action registry projections.
- [x] [parallel] r[workspace_shell_components.meteorite.diagnostics.scenario] Add negative tests or fixtures showing invalid actions and unsupported providers remain visible.

## Phase 3: Showcase and evidence

- [x] [serial] r[workspace_shell_components.meteorite.showcase] Add `met-showcase` coverage for a normal workspace shell with mixed task statuses.
- [x] [serial] r[workspace_shell_components.meteorite.showcase.scenario] Add `met-showcase` coverage for edge states such as stale IDs, missing adapters, and disabled actions.
- [x] [serial] [depends:verification] Run focused Meteorite checks, showcase smoke evidence, pre-commit or documented blocker, and Cairn validation/gates.
