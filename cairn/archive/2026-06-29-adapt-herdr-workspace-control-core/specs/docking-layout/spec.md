# Docking Layout Specification Delta

## Purpose

Extends docking safety contracts so workspace shell commands can use live pane IDs without corrupting durable persisted layouts.

## Requirements

### Requirement: Live and durable ID separation
r[docking_layout.live_vs_durable_ids] The system MUST distinguish compacting live workspace, tab, and pane IDs from durable persisted layout IDs, and MUST reject stale live IDs with deterministic diagnostics before applying docking or workspace shell mutations.

#### Scenario: Stale live pane ID is rejected
r[docking_layout.live_vs_durable_ids.scenario]
- GIVEN a pane live ID previously referred to a pane that has since been closed and compacted away
- WHEN a workspace shell or docking command targets that stale live ID
- THEN the operation is rejected with a deterministic stale-ID diagnostic and the current docking layout remains unchanged.
