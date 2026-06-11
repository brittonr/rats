# Focus Accessibility Specification

## Purpose

Defines the `focus-accessibility` capability.

## Requirements

### Requirement: Shared focus graph
r[focus_accessibility.graph] The system MUST provide a renderer-neutral focus graph with focus scopes, focusable nodes, order edges, roles, labels, disabled flags, hidden flags, and active focus state.

#### Scenario: Nested focus scopes are explicit
r[focus_accessibility.graph.scenario]
- GIVEN an application has panels, menus, dialogs, lists, and form controls
- WHEN it registers focus nodes and scopes
- THEN the focus graph records traversal order, nesting, roles, labels, disabled state, hidden state, and the active node without renderer-specific attributes.

### Requirement: Deterministic focus traversal
r[focus_accessibility.traversal] The system MUST implement focus traversal, roving focus, modal focus traps, activation eligibility, and focus restoration as pure deterministic transforms.

#### Scenario: Modal trap keeps focus inside scope
r[focus_accessibility.traversal.scenario]
- GIVEN a modal scope is active with enabled and disabled focusable nodes
- WHEN traversal or activation is requested
- THEN focus remains inside the modal scope, skips disabled or hidden nodes, and reports deterministic diagnostics when no valid target exists.

### Requirement: Accessibility renderer adapters
r[focus_accessibility.adapters] The system SHALL expose renderer adapters that map shared focus and semantic metadata to Meteorite ARIA/live-region behavior and Subwayrat focus styling or status announcements.

#### Scenario: Shared semantics become platform output
r[focus_accessibility.adapters.scenario]
- GIVEN a focus transition emits role, label, shortcut, and status metadata
- WHEN Meteorite and Subwayrat adapters consume the transition
- THEN Meteorite receives appropriate accessible web metadata and Subwayrat receives deterministic focus/status information for terminal presentation.

### Requirement: Widget focus integration
r[focus_accessibility.integration] The system SHOULD integrate shared focus metadata into command palettes, leader-key overlays, chrome menus, dialogs, tables, trees, and forms.

#### Scenario: Composite widgets expose focus semantics
r[focus_accessibility.integration.scenario]
- GIVEN a composite widget manages internal navigation
- WHEN it integrates the shared focus model
- THEN the widget exposes active item, disabled items, labels, roles, shortcuts, and announcements through shared focus semantics.
