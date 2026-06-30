## ADDED Requirements

### Requirement: Leader-key workspace command replay
r[terminal_ide_kit.leader_key_workspace_replay] The system SHOULD publish leader-key replay evidence for workspace command surfaces that share action identifiers with menus, keymaps, palettes, and shortcut help.

#### Scenario: Leader-key replay exposes workspace action parity
r[terminal_ide_kit.leader_key_workspace_replay.scenario]
- GIVEN a workspace command is available through leader-key projection
- WHEN replay activates the command through a submenu path
- THEN documentation evidence lists the fixture ID, shared action ID, final state assertion, and BLAKE3 state hash.
