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

### Requirement: Drag and resize session model
r[docking_layout.drag_resize_session_model] The system MUST model splitter resize, panel drag, tab reorder, dock targeting, floating-panel movement, and frame-handle resize as pure drag/resize session state with explicit start, update, preview, commit, cancel, target, constraints, and diagnostics fields.

#### Scenario: Unsupported drag phase fails closed
r[docking_layout.drag_resize_session_model.scenario]
- GIVEN a renderer reports a drag update without a valid drag start, a stale target, a disabled handle, or an unsupported pointer phase
- WHEN the drag/resize reducer evaluates the event
- THEN it returns a deterministic diagnostic and preserves the previous accepted docking layout.

### Requirement: Declarative drag and resize preview
r[docking_layout.drag_resize_preview] The system SHALL compute declarative ghost, drop-zone, resize-preview, allowed-state, and rejection-diagnostic metadata from explicit hit-map, shell geometry, and docking state inputs.

#### Scenario: Drop preview ranks stable candidates
r[docking_layout.drag_resize_preview.scenario]
- GIVEN a dragged panel overlaps multiple valid dock zones with equal visual priority
- WHEN preview metadata is computed
- THEN the candidates are ordered with deterministic tie-breakers and the selected preview target is stable across renderers.

### Requirement: Drag and resize commit integration
r[docking_layout.drag_resize_commit] The system MUST convert accepted drag/resize commits into shared docking intents and MUST reject invalid commits without directly mutating renderer-owned layout state.

#### Scenario: Invalid splitter resize preserves layout
r[docking_layout.drag_resize_commit.scenario]
- GIVEN a splitter resize commit would violate minimum constraints or target a stale pane
- WHEN the drag/resize commit is applied
- THEN the shared docking core reports a deterministic diagnostic and the previous layout remains unchanged.

### Requirement: Drag and resize renderer adapters
r[docking_layout.drag_resize_renderer_adapters] The system SHOULD provide Meteorite and Subwayrat adapters that wire pointer or keyboard route outcomes into shared drag/resize sessions and render preview metadata without owning docking mutation policy.

#### Scenario: Renderer adapters produce equivalent docking intent
r[docking_layout.drag_resize_renderer_adapters.scenario]
- GIVEN Meteorite and Subwayrat perform equivalent tab-reorder or splitter-resize interactions
- WHEN each adapter commits the session
- THEN both produce equivalent shared docking intents, accepted layouts, and diagnostics while rendering previews differently.

### Requirement: Pointer drag adapter wiring
r[docking_layout.pointer_drag_adapter_wiring] The system SHALL wire shared pointer route outcomes into docking drag and resize sessions for splitter resize, panel drag, tab reorder, dock targeting, floating-panel movement, frame-handle resize, preview, commit, and cancel without mutating renderer-owned layout state directly.

#### Scenario: Equivalent pointer drags produce equivalent docking intents
r[docking_layout.pointer_drag_adapter_wiring.scenario]
- GIVEN Meteorite and Subwayrat adapters route equivalent pointer drag sequences over equivalent docking hit maps
- WHEN each adapter starts, updates, previews, commits, or cancels the drag or resize session
- THEN both produce equivalent shared docking intents, accepted layouts, preview metadata, and diagnostics while leaving DOM and terminal drawing renderer-owned.

#### Scenario: Missing drag start fails closed
r[docking_layout.pointer_drag_adapter_wiring.invalid]
- GIVEN a renderer reports a drag update, release, or resize commit without a valid captured drag start
- WHEN the shared docking adapter evaluates the event sequence
- THEN it returns a deterministic missing-start diagnostic and preserves the previous accepted docking layout.

### Requirement: Window and panel shell model
r[docking_layout.window_panel_shell_model] The system MUST provide a renderer-neutral shell model for framed panels and floating windows with stable panel IDs, title/header metadata, active state, z-order, visibility, declarative control buttons, client content slots, and deterministic diagnostics.

#### Scenario: Invalid shell state fails closed
r[docking_layout.window_panel_shell_model.scenario]
- GIVEN shell state contains duplicate panel IDs, a stale focused panel, an empty required title, a hidden active panel, or a control without an action target
- WHEN the shell model is validated
- THEN it reports deterministic diagnostics and preserves a safe renderable shell without panicking or mutating docking state.

### Requirement: Window and panel shell geometry
r[docking_layout.window_panel_shell_geometry] The system MUST compute header, border, control, resize-affordance, body, and client content regions through pure deterministic helpers using explicit container dimensions and shell options.

#### Scenario: Tiny frame exposes safe client region
r[docking_layout.window_panel_shell_geometry.scenario]
- GIVEN a viewport is too small for the preferred window frame, header controls, or border spacing
- WHEN shell geometry is computed
- THEN regions are clamped, elided, or marked unavailable with deterministic diagnostics and without underflow or overlapping client rectangles.

### Requirement: Window and panel shell adapters
r[docking_layout.window_panel_shell_adapters] The system SHALL provide Meteorite and Subwayrat adapters that render the shared shell model around caller-owned panel content while leaving pointer routing, application state mutation, and process ownership outside the shell renderer.

#### Scenario: Renderers share shell semantics
r[docking_layout.window_panel_shell_adapters.scenario]
- GIVEN equivalent shell models are projected into Meteorite and Subwayrat
- WHEN each renderer draws active, inactive, floating, disabled-control, and diagnostic panel states
- THEN both expose the same panel IDs, titles, active state, control action IDs, diagnostics, and caller-owned client content slots even though visual styling differs.
