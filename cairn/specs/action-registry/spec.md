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
