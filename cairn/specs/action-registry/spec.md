# Action Registry Specification

## Purpose

Defines the `action-registry` capability.

## Requirements

### Requirement: Shared action descriptors
r[action_registry.descriptors] The system MUST define renderer-neutral action descriptors with stable IDs, labels, optional descriptions, optional shortcuts, optional icons, categories, source metadata, and deterministic enablement state.

#### Scenario: Registry snapshot preserves action metadata
r[action_registry.descriptors.scenario]
- GIVEN a set of valid action descriptors from multiple contributors
- WHEN the action registry builds a snapshot
- THEN the snapshot preserves each descriptor's stable ID, display metadata, source metadata, category, shortcut, and enablement state without renderer-specific fields.

### Requirement: Renderer projection adapters
r[action_registry.projections] The system SHALL expose deterministic projections from action registry snapshots into keymap bindings, leader-key entries, command palette items, menu items, toolbar items, and shortcuts overlay sections.

#### Scenario: One registry feeds multiple command surfaces
r[action_registry.projections.scenario]
- GIVEN a registry snapshot containing enabled and disabled actions
- WHEN TUI and Meteorite adapters project that snapshot into their local UI models
- THEN each projection uses the same action IDs, labels, shortcuts, category ordering, and enablement decisions while keeping rendering concerns outside `ratcore`.

### Requirement: Action conflict diagnostics
r[action_registry.conflicts] The system MUST report deterministic diagnostics for duplicate action IDs, malformed descriptors, and shortcut conflicts before renderer adapters activate actions.

#### Scenario: Conflicting shortcuts fail closed
r[action_registry.conflicts.scenario]
- GIVEN two enabled actions claim the same shortcut in the same mode or command scope
- WHEN the registry validates the contributors
- THEN validation reports the conflicting action IDs and shortcut scope, and projections do not emit an active ambiguous binding.

### Requirement: Workspace control projection
r[action_registry.workspace_control_projection] The system SHALL project workspace shell commands into action registry descriptors with stable IDs, labels, categories, shortcuts, enablement state, focus policy metadata, and deterministic diagnostics.

#### Scenario: Workspace command appears consistently
r[action_registry.workspace_control_projection.scenario]
- GIVEN a workspace shell command can be invoked from a keymap, menu, context menu, command palette, and shortcut help surface
- WHEN the action registry projects the command metadata
- THEN every surface receives the same action ID, label, category, shortcut, enablement state, focus policy metadata, and disabled-action diagnostic.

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

### Requirement: Desktop menu schema
r[action_registry.desktop_menu_schema] The system MUST define renderer-neutral desktop menu projection data for menu bars, context menus, submenus, separators, groups, accelerators, mnemonics, checked items, radio items, disabled reasons, action IDs, and deterministic ordering.

#### Scenario: Nested menu projection preserves action identity
r[action_registry.desktop_menu_schema.scenario]
- GIVEN a registry contains file, edit, view, and pane actions with submenu grouping, separators, checked state, and shortcuts
- WHEN the desktop menu projection is built
- THEN each renderable item preserves the shared action ID, label, shortcut, enabled state, checked/radio state, group membership, and menu hierarchy.

### Requirement: Desktop menu validation
r[action_registry.desktop_menu_validation] The system MUST report deterministic diagnostics for duplicate menu item IDs, malformed hierarchy, duplicate mnemonics within one menu scope, invalid radio groups, missing checked-state sources, and shortcut conflicts before renderer adapters activate menu actions.

#### Scenario: Duplicate mnemonic disables ambiguous activation
r[action_registry.desktop_menu_validation.scenario]
- GIVEN two enabled sibling menu items declare the same mnemonic
- WHEN desktop menu validation runs
- THEN it reports the conflicting item IDs and projects the ambiguous mnemonic as inactive so renderers cannot activate the wrong action.

### Requirement: Desktop menu focus projection
r[action_registry.desktop_menu_focus_projection] The system SHALL project desktop menu items into shared focus and accessibility metadata with roles, labels, active item, disabled state, shortcut text, submenu state, and activation eligibility.

#### Scenario: Disabled submenu item remains focus-visible
r[action_registry.desktop_menu_focus_projection.scenario]
- GIVEN a submenu contains enabled actions, disabled actions, separators, and checked items
- WHEN focus metadata is projected
- THEN disabled actionable items remain visible with disabled diagnostics, separators are skipped by traversal, and active focus never lands on hidden or separator-only rows.

### Requirement: Desktop menu renderer projection
r[action_registry.desktop_menu_renderer_projection] The system SHOULD provide Meteorite and Subwayrat renderer projections for menu bars, context menus, toolbars, and shortcut help surfaces using the same desktop menu schema.

#### Scenario: Renderers share desktop menu semantics
r[action_registry.desktop_menu_renderer_projection.scenario]
- GIVEN equivalent desktop menu projection data is consumed by Meteorite and Subwayrat
- WHEN each renderer displays menu bars, nested submenus, context menus, checked items, radio groups, and disabled entries
- THEN both expose the same action IDs, labels, accelerator text, mnemonic diagnostics, checked/radio state, and activation eligibility while styling locally.
