## Context

Rats already has renderer-neutral interaction replay requirements. The Herdr adaptation should strengthen that system with wait predicates for workspace shell state, not add sleeps, real clocks, terminal scraping, or process control to the replay core.

## Decisions

### 1. Waits consume deterministic state snapshots

**Choice:** A replay wait condition evaluates explicit model snapshots, pane content snapshots, status updates, layout summaries, or diagnostic events supplied to the runner.

**Rationale:** Replay remains deterministic and testable without terminal or browser runtimes.

### 2. No wall-clock behavior in the core

**Choice:** The pure runner uses ordered replay events and bounded evaluation budgets supplied as data, while any real-time polling belongs to imperative harnesses outside `ratcore`.

**Rationale:** Functional-core tests should not sleep, poll the environment, or depend on process timing.

### 3. Fail closed on unmet waits

**Choice:** Missing targets, unsupported predicates, unmet predicates, stale focus, disabled commands, and impossible geometry produce deterministic diagnostics and preserve the last accepted state.

**Rationale:** Waiters are validation gates; they must not silently pass or repair invalid scripts.

### 4. Publish workspace shell replay fixtures

**Choice:** Add fixture groups for split/focus/no-focus/status/stale-ID scenarios and bind accepted outcomes to deterministic snapshot evidence.

**Rationale:** Workspace orchestration is high-interaction behavior and should have the same positive/negative replay discipline as tree and command palette widgets.

## Risks / Trade-offs

- Real applications may still need live polling helpers. Keep those as imperative shell utilities that feed deterministic events into the replay runner.
- Pane content snapshots can become renderer-specific. The first slice should compare logical content rows or model summaries, not DOM pixels or terminal cells.
- Wait predicates can grow broad. Start with workspace status, pane content presence, layout shape, focus target, and diagnostic presence.
