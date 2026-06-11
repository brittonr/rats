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
