# Docking Layout Specification Delta

## Purpose

Extends docking layout semantics so `ratcore` becomes the shared logical source of truth for Meteorite and Subwayrat docking behavior.

## Requirements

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
