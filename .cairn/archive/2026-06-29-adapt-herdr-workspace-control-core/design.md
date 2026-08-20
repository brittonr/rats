## Context

The goal is to adapt Herdr's useful product contracts without turning Rats into a terminal multiplexer. Rats should own pure shell state, command semantics, diagnostics, and renderer projections. Applications remain responsible for process execution, PTYs, sockets, browser APIs, and other imperative effects.

## Decisions

### 1. Put workspace shell state in the functional core

**Choice:** Add a pure `ratcore` workspace shell model with workspaces, tabs, panes, focus, task status, diagnostics, live IDs, and durable persisted IDs.

**Rationale:** Subwayrat and Meteorite can share semantics while rendering and input handling remain renderer-owned.

### 2. Distinguish live IDs from durable IDs

**Choice:** Treat session-visible workspace, tab, and pane IDs as compacting live IDs, and treat persisted layout IDs as durable IDs with explicit restore validation.

**Rationale:** Herdr's compacting ID warning maps directly to a Rats safety invariant: stale live IDs must fail deterministically instead of mutating the wrong pane.

### 3. Use a pure command reducer plus explicit effects

**Choice:** Commands return an updated model plus diagnostics and declarative effect requests. Shells or applications execute effects such as starting processes, reading task output, or connecting status providers.

**Rationale:** This preserves functional-core / imperative-shell separation and keeps workspace behavior testable without standing up terminals, browsers, or agents.

### 4. Make no-focus behavior first-class

**Choice:** Background tab and pane creation must include an explicit focus policy, and the default background policy must preserve the previously focused pane.

**Rationale:** IDE shells need logs, tests, previews, and helper agents without surprising focus jumps.

### 5. Project commands through the action registry

**Choice:** Workspace shell commands should expose action descriptors and enablement diagnostics that feed menus, keymaps, command palettes, shortcut help, and context menus.

**Rationale:** Existing Rats action registry work already solves command surface consistency.

## Risks / Trade-offs

- A workspace shell model can overlap with docking. Keep docking responsible for panel layout geometry and make workspace shell responsible for workspace/tab/pane orchestration and status.
- Renderer shells may need affordances the core does not model in the first slice. Report unsupported commands with diagnostics instead of adding renderer-specific state to `ratcore`.
- Process/agent status should come from application-provided adapters, not screen scraping.
