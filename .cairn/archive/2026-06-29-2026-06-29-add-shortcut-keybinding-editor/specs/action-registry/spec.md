# Action Registry Specification Delta

## Purpose

Extends `action-registry` with a reusable shortcut/keybinding editor model and reducer.

## Requirements

### Requirement: Keybinding editor model
r[action_registry.keybinding_editor_model] The system MUST provide a renderer-neutral keybinding editor model derived from action registry snapshots, default shortcuts, user overrides, command scopes, reserved binding policy, search/filter state, changed-state summaries, and deterministic diagnostics.

#### Scenario: Editor model reports malformed overrides
r[action_registry.keybinding_editor_model.scenario]
- GIVEN user shortcut overrides contain unknown action IDs, malformed modifiers, duplicate bindings, reserved bindings, or disabled action targets
- WHEN the keybinding editor model is built
- THEN it reports deterministic diagnostics while preserving valid action rows and default shortcut metadata.

### Requirement: Shortcut capture reducer
r[action_registry.shortcut_capture_reducer] The system MUST apply shortcut capture, validate, assign, clear, reset, and conflict-resolution commands as pure deterministic transforms without reading keyboard devices, DOM events, terminal events, files, or clocks.

#### Scenario: Conflicting shortcut is rejected
r[action_registry.shortcut_capture_reducer.scenario]
- GIVEN a user captures a shortcut already assigned to another enabled action in the same scope
- WHEN the reducer validates the rebind command
- THEN it reports the conflicting action IDs, preserves the previous accepted bindings, and exposes recovery actions for clear, reset, or choose another shortcut.

### Requirement: Keybinding editor projection
r[action_registry.keybinding_editor_projection] The system SHALL project command rows, categories, search matches, current shortcut text, default shortcut text, changed markers, recorder state, conflict callouts, reset actions, clear actions, and disabled diagnostics from the editor model.

#### Scenario: Filtered editor keeps diagnostics visible
r[action_registry.keybinding_editor_projection.scenario]
- GIVEN the editor is filtered by query and one matching command has a shortcut conflict
- WHEN projection rows are built
- THEN the matching command row includes current/default shortcut text, changed state, conflict diagnostics, and recovery actions without hiding unrelated global conflict summaries.

### Requirement: Keybinding editor renderer adapters
r[action_registry.keybinding_editor_renderer_adapters] The system SHOULD provide Meteorite and Subwayrat adapters that render the keybinding editor projection and normalize platform key capture into shared shortcut-capture inputs.

#### Scenario: Renderers share rebind validation
r[action_registry.keybinding_editor_renderer_adapters.scenario]
- GIVEN Meteorite and Subwayrat capture equivalent keybinding edits for the same action and scope
- WHEN each adapter normalizes input and calls the shared reducer
- THEN both produce equivalent accepted bindings, diagnostics, changed-state summaries, and recovery actions while displaying platform-specific key labels locally.
