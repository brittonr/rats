## ADDED Requirements

### Requirement: Leader-key replay fixtures
r[interaction_replay.leader_key_fixtures] The system SHALL include renderer-neutral leader-key replay fixtures with at least one valid multi-step script and one invalid or boundary script covering submenu navigation, action activation, disabled actions, stale focus targets, and unsupported keys.

#### Scenario: Leader-key replay drives shared menu state
r[interaction_replay.leader_key_fixtures.scenario]
- GIVEN a leader-key replay fixture starts with a deterministic root menu and workspace submenu
- WHEN the script opens the submenu and activates an action
- THEN the replay verifies the current menu path, selected action, closed menu state, and deterministic state snapshot.

#### Scenario: Invalid leader-key replay fails closed
r[interaction_replay.leader_key_fixtures.invalid]
- GIVEN a leader-key replay script targets a disabled action, stale focus owner, or unsupported key
- WHEN the deterministic replay runner evaluates the script
- THEN it reports stable diagnostics and preserves the last accepted leader-key state without dispatching an action.
