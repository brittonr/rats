# Docking Layout Specification Delta

## Purpose

Extends `docking-layout` with a reusable drag/resize affordance layer over the shared docking core.

## Requirements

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
