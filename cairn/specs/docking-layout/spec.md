# Docking Layout Specification

## Purpose

Defines the `docking-layout` capability.

## Requirements

### Requirement: Shared docking layout model
r[docking_layout.model] The system MUST provide a renderer-neutral docking model with stable panel IDs, split nodes, tab groups, floating panels, focus state, and geometry constraints.

#### Scenario: Layout tree represents an IDE workspace
r[docking_layout.model.scenario]
- GIVEN a workspace with sidebars, editor panels, tabs, and floating tools
- WHEN the docking model represents the workspace
- THEN it stores the panel tree, tab membership, floating panel records, focus state, and constraints without renderer-specific component content.

### Requirement: Deterministic docking operations
r[docking_layout.operations] The system MUST implement split, dock, undock, tab, reorder, focus, resize, and restore operations as pure deterministic transforms.

#### Scenario: Invalid docking intent is rejected
r[docking_layout.operations.scenario]
- GIVEN a docking intent references unknown panels, impossible drop targets, cyclic tree placement, or conflicting size constraints
- WHEN the operation is applied
- THEN the core rejects the intent with deterministic diagnostics and leaves the previous layout unchanged.

### Requirement: Versioned layout persistence
r[docking_layout.persistence] The system SHALL persist and restore docking layouts with schema version, panel IDs, constraints, and validation diagnostics.

#### Scenario: Corrupted persisted layout fails safely
r[docking_layout.persistence.scenario]
- GIVEN a persisted layout has missing panels, malformed tree nodes, duplicate IDs, or unsupported schema version
- WHEN the layout is restored
- THEN the core reports deterministic issues and returns a safe fallback or no restored layout according to caller policy.

### Requirement: Docking renderer adapters
r[docking_layout.adapters] The system SHOULD provide adapters for Meteorite docking and Subwayrat split or scroll-tiled workspace surfaces while leaving hit-testing and visuals renderer-owned.

#### Scenario: Web and TUI shells share docking semantics
r[docking_layout.adapters.scenario]
- GIVEN equivalent docking intents from a web drag/drop shell and a TUI keyboard shell
- WHEN adapters apply those intents to the shared core
- THEN both shells produce the same logical layout state and child regions for rendering.

### Requirement: Shared docking core convergence
r[docking_layout.shared_core_convergence] The system MUST make `ratcore` the renderer-neutral source of truth for docking panel IDs, split ratios, tab group semantics, focus state, geometry constraints, operation validation, and deterministic diagnostics used by both Meteorite and Subwayrat adapters.

#### Scenario: Shared core applies equivalent docking intent
r[docking_layout.shared_core_convergence.scenario]
- GIVEN Meteorite and Subwayrat shells produce equivalent logical docking intents for splitting, tabbing, focusing, resizing, or restoring panels
- WHEN the intents are applied to the shared `ratcore` docking model
- THEN the resulting panel tree, tab membership, focus state, constraints, and diagnostics are equivalent without depending on renderer-specific hit-testing or visuals.

### Requirement: Adapter parity evidence
r[docking_layout.adapter_parity_evidence] The system SHALL include deterministic adapter parity tests proving that equivalent web and TUI docking intents produce equivalent shared logical layouts, while allowing renderer-owned geometry and presentation to differ.

#### Scenario: Renderer geometry differs but logical layout matches
r[docking_layout.adapter_parity_evidence.scenario]
- GIVEN a web drag/drop adapter and a TUI keyboard adapter target the same shared docking model
- WHEN both adapters perform equivalent split, tab, focus, and resize intents
- THEN parity tests compare the shared logical layout and diagnostics rather than DOM pixels or terminal cells.

### Requirement: Legacy layout migration diagnostics
r[docking_layout.legacy_layout_migration] The system MUST restore supported existing Meteorite presets and persisted layout schemas through the shared core, or return deterministic migration diagnostics with a safe fallback when a layout has duplicate IDs, missing panels, unsupported schema version, or incompatible constraints.

#### Scenario: Unsupported persisted layout falls back safely
r[docking_layout.legacy_layout_migration.scenario]
- GIVEN a persisted Meteorite docking layout uses an unsupported schema version or contains invalid panel references
- WHEN the layout is restored through the shared docking core
- THEN the system reports deterministic migration diagnostics and returns a safe fallback layout or no restored layout according to caller policy.

### Requirement: Live and durable ID separation
r[docking_layout.live_vs_durable_ids] The system MUST distinguish compacting live workspace, tab, and pane IDs from durable persisted layout IDs, and MUST reject stale live IDs with deterministic diagnostics before applying docking or workspace shell mutations.

#### Scenario: Stale live pane ID is rejected
r[docking_layout.live_vs_durable_ids.scenario]
- GIVEN a pane live ID previously referred to a pane that has since been closed and compacted away
- WHEN a workspace shell or docking command targets that stale live ID
- THEN the operation is rejected with a deterministic stale-ID diagnostic and the current docking layout remains unchanged.
