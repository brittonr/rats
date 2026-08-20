# Docking Layout Specification Delta

## Purpose

Connects full mouse pointer routing to shared docking drag, resize, preview, and commit semantics.

## Requirements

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
