# Action Registry Specification Delta

## Purpose

Extends `action-registry` with desktop action/menu semantics shared by Meteorite and Subwayrat.

## Requirements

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
