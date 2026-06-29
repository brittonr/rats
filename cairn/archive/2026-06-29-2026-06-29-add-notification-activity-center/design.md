## Context

Toasts are useful for transient feedback, but desktop shells also need a persistent activity view. Background tasks, diagnostics, warnings, and agent/process events should be visible after a toast times out. The shared model should not own clocks, filesystem persistence, process supervision, or notification delivery services.

## Decisions

### 1. Separate notification records from delivery

**Choice:** Model notifications and activities as in-memory records with explicit status, timestamps supplied by callers, grouping keys, severity, actions, and diagnostics.

**Rationale:** Applications own external event sources and persistence. The core can validate and project the data deterministically.

### 2. Project multiple surfaces from one model

**Choice:** The same model should produce toast stack items, activity tray summaries, inbox rows, status bar badges, and command/action targets.

**Rationale:** A notification should not need separate state for each renderer surface.

### 3. Use explicit lifecycle commands

**Choice:** Acknowledge, dismiss, snooze, clear, group-expand, and action-invoke are typed commands validated by the pure core.

**Rationale:** Renderer callbacks should not mutate notification state directly.

### 4. Keep retention policy caller-owned

**Choice:** The shared core validates explicit expiry/retention fields but does not read clocks or delete entries by itself.

**Rationale:** This preserves deterministic tests and avoids hidden time dependence.

## Risks / Trade-offs

- A notification center can grow into task/process management. Keep it to projection and lifecycle commands over supplied records.
- Time-based expiry needs care. Use caller-provided timestamps and explicit sweep commands rather than reading system time.
- Cross-renderer presentation will differ. Parity should compare state, actions, unread counts, diagnostics, and lifecycle outcomes.
