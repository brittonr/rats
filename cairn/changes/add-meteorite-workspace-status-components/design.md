## Context

The Meteorite adaptation should be a UI projection over shared workspace shell state. It should not reimplement Herdr's multiplexer, terminal process management, or screen-detection behavior. Applications provide status adapters and effect handlers; Meteorite renders state and emits typed action callbacks.

## Decisions

### 1. Components consume a shared view model

**Choice:** Add components that accept workspace, tab, pane, task status, action, and diagnostic view-model data derived from the shared shell core.

**Rationale:** Rendering stays reusable and deterministic, while app-specific process state stays outside Meteorite.

### 2. Keep mouse-first interactions explicit

**Choice:** Components expose callbacks for clicking panes, selecting tabs, opening context menus, and dragging split controls instead of mutating global state directly.

**Rationale:** This matches Herdr's mouse-first ergonomics while preserving Rats' functional core and renderer adapter boundaries.

### 3. Use action registry metadata for commands

**Choice:** Context menus, command buttons, shortcut hints, and disabled states consume action registry projections from the workspace shell model.

**Rationale:** The same command metadata should drive Meteorite and Subwayrat surfaces.

### 4. Surface diagnostics as UI, not logs

**Choice:** Missing adapters, unsupported providers, stale IDs, restore failures, and disabled actions render as diagnostic rows or callouts in the workspace status UI.

**Rationale:** The workspace shell is operational UI; failures need to be visible to users and test fixtures.

## Risks / Trade-offs

- Component APIs can grow too broad if they expose raw core internals. Use a narrow view model tailored to rendering.
- Dragging split borders is renderer-specific. Meteorite should emit intent callbacks and let the shared shell or docking core validate the resulting command.
- Some applications may not have task or agent status providers. The UI should render unknown or unsupported explicitly.
