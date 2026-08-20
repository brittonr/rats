# Action Registry Specification Delta

## Purpose

Extends shared action projections so workspace shell commands appear consistently across command surfaces.

## Requirements

### Requirement: Workspace control projection
r[action_registry.workspace_control_projection] The system SHALL project workspace shell commands into action registry descriptors with stable IDs, labels, categories, shortcuts, enablement state, focus policy metadata, and deterministic diagnostics.

#### Scenario: Workspace command appears consistently
r[action_registry.workspace_control_projection.scenario]
- GIVEN a workspace shell command can be invoked from a keymap, menu, context menu, command palette, and shortcut help surface
- WHEN the action registry projects the command metadata
- THEN every surface receives the same action ID, label, category, shortcut, enablement state, focus policy metadata, and disabled-action diagnostic.
