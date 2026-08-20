## Context

Leader-key already has a renderer-neutral menu state machine and builder. The missing piece is replay evidence that treats it like other high-interaction widgets. The replay target should wrap existing menu behavior rather than duplicating reducer logic.

## Decisions

### 1. Use the existing leader-key state machine

**Choice:** The replay adapter constructs a deterministic `LeaderMenu<String>` and applies logical key events through `handle_input`.

**Rationale:** This keeps the replay fixture as evidence over the production pure core instead of a parallel model.

### 2. Keep disabled-state checks in the replay adapter

**Choice:** The fixture menu includes an action ID that is known but disabled by replay policy. Validation rejects that key before mutating the leader menu.

**Rationale:** Existing leader menu entries do not own enablement, while replay evidence needs a fail-closed disabled action path.

### 3. Avoid renderer or terminal dependencies

**Choice:** Scripts use logical `ReplayEvent::Key` values and deterministic state snapshots only.

**Rationale:** Renderer shells remain responsible for translating physical keys; Ratcore owns deterministic behavior and diagnostics.

## Risks / Trade-offs

- The first slice covers semantic menu state and action activation, not a rendered menu snapshot. Renderer artifacts can be added after the pure adapter is accepted.
- Disabled action semantics are replay-policy evidence, not a new public leader-key menu enablement feature.
