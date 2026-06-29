## Phase 1: Editor model and projection

- [x] [serial] r[action_registry.keybinding_editor_model] Define keybinding editor state over action descriptors, default shortcuts, user overrides, scopes, reserved bindings, search query, changed state, and diagnostics.
- [x] [parallel] r[action_registry.keybinding_editor_model.scenario] Add positive and negative tests for empty registries, disabled actions, duplicate overrides, reserved shortcuts, and malformed user overrides.

## Phase 2: Capture and rebind reducer

- [x] [serial] r[action_registry.shortcut_capture_reducer] Implement pure shortcut capture, validate, assign, clear, reset, and conflict-resolution commands.
- [x] [parallel] r[action_registry.shortcut_capture_reducer.scenario] Add negative tests for empty shortcut capture, unsupported keys, malformed modifiers, scope conflicts, reserved shortcuts, stale actions, and disabled actions.
- [x] [serial] r[action_registry.keybinding_editor_projection] Project command rows, recorder state, conflict callouts, reset/clear actions, and changed-state summaries.

## Phase 3: Renderer adapters and evidence

- [x] [serial] r[action_registry.keybinding_editor_renderer_adapters] Add Meteorite and Subwayrat adapters for keybinding editor projections and normalized key capture.
- [x] [parallel] r[action_registry.keybinding_editor_renderer_adapters.scenario] Add showcase/replay evidence for successful rebind, conflict rejection, reset, clear, reserved shortcut, and unsupported key cases.
- [x] [serial] [depends:verification] Run focused Ratcore, renderer adapter, replay, and Cairn validation/gates.
