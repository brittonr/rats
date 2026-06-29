## ADDED Requirements

### Requirement: Workspace shell renderer snapshots
r[terminal_ide_kit.workspace_shell_renderer_snapshots] The system SHOULD publish renderer-owned DOM and TUI snapshot artifact evidence for workspace shell replay fixtures, and SHOULD keep those artifacts bound to the shared replay state hashes and logical workspace snapshot hashes.

#### Scenario: Renderer snapshots expose shared replay behavior
r[terminal_ide_kit.workspace_shell_renderer_snapshots.scenario]
- GIVEN workspace shell replay evidence includes positive and negative fixture outcomes
- WHEN Terminal IDE or workspace shell documentation publishes renderer evidence
- THEN it lists the DOM and TUI artifact paths, renderer labels, generator identity, BLAKE3 artifact hashes, replay state hashes, logical snapshot hashes, and diagnostics for each fixture.
