# Headless Component Contracts Specification Delta

## Purpose

Defines one shared time-input interaction model for the maintained Subwayrat and Meteorite adapters.

## ADDED Requirements

### Requirement: Time-input ownership inventory

r[time_input_model.inventory] The system MUST inventory accepted time, field drafts, active field, partial input, validation, commit, cancellation, external synchronization, callback order, projection, and renderer ownership before migration.

#### Scenario: Pilot scope remains exact

r[time_input_model.inventory.scenario]
- GIVEN calendar, time input, date range, duration, locale, and time-zone features are related
- WHEN the inventory defines the pilot
- THEN it MUST select the two maintained time-input adapters and MUST NOT classify the other feature families as migrated.

### Requirement: Stable time-input model

r[time_input_model.model] The shared model MUST use `ClockTime`, explicit hour and minute roles, bounded field drafts, caller-controlled accepted value, atomic generation, and explicit commit policy.

#### Scenario: Invalid draft does not corrupt accepted time

r[time_input_model.model.scenario]
- GIVEN a draft is partial, empty, oversized, non-numeric, out of range, or stale
- WHEN the model validates the input
- THEN it MUST preserve the accepted time, bound draft state, and return deterministic status or diagnostics without partial commit.

### Requirement: Pure time-input reducer

r[time_input_model.reducer] The reducer MUST process field focus, draft replacement, digit entry, increment, decrement, field movement, commit, cancel, and external replacement through deterministic accepted or preserved transitions with typed intents and diagnostics.

#### Scenario: Complete candidate remains caller-controlled

r[time_input_model.reducer.scenario]
- GIVEN both field drafts form a valid time
- WHEN commit or compatibility auto-commit policy processes the candidate
- THEN the reducer MUST return a typed change proposal and MUST change accepted time only after an explicit commit message.

### Requirement: Explicit time-input policy

r[time_input_model.policy] The system MUST document draft bounds, partial-input handling, field order, wrap arithmetic, validation timing, proposal, commit, cancel, external replacement, and stale-generation policy before adapters migrate.

#### Scenario: Existing renderer differences are explicit

r[time_input_model.policy.scenario]
- GIVEN terminal digit entry and browser number input use different event and commit behavior
- WHEN shared policy selects or configures behavior
- THEN tests and evidence MUST name each compatibility, callback-order, focus, accessibility, or user-visible change.

### Requirement: Time-input projection and semantics

r[time_input_model.projection] The shared projection MUST expose hour, separator, and minute parts with stable roles, accepted and draft values, active state, validity, completeness, eligible actions, relationships, and semantic output.

#### Scenario: Adapters do not recompute validity

r[time_input_model.projection.scenario]
- GIVEN an accepted time-input model
- WHEN visual and accessibility adapters build output
- THEN both MUST consume the same draft validity, active role, accepted value, and available actions without another validation policy.

### Requirement: Time-input renderer adapters

r[time_input_model.adapters] Subwayrat and Meteorite adapters MUST normalize physical input into shared messages and translate shared projections and intents into renderer-owned controls, focus, drawing, markup, and callbacks.

#### Scenario: Renderers share semantic transitions

r[time_input_model.adapters.scenario]
- GIVEN equivalent model state, policy, and semantic input
- WHEN both adapters process the sequence
- THEN accepted state, intents, projection, and diagnostics MUST agree while native text mechanics, focus APIs, geometry, and presentation remain local.

### Requirement: Time-input component boundary

r[time_input_model.component_boundary] The adapters MUST preserve controlled Meteorite properties and documented Subwayrat compatibility through explicit proposal and commit adaptation without exposing writable shared state.

#### Scenario: Callback order follows transition order

r[time_input_model.component_boundary.scenario]
- GIVEN a candidate is valid, invalid, canceled, replaced, or stale
- WHEN an adapter handles the transition
- THEN proposal, callback, commit, focus, and diagnostic order MUST follow the documented policy without committing rejected input.

### Requirement: Time-input framework and authority boundary

r[time_input_model.boundary] Shared time-input logic MUST remain pure and MUST NOT own renderer controls, focus APIs, callbacks, clocks, locale data, time zones, executors, I/O, persistence, or application authorization.

#### Scenario: Time proposal cannot schedule work

r[time_input_model.boundary.scenario]
- GIVEN a valid candidate produces a change proposal
- WHEN the caller receives the proposal
- THEN the caller MUST attach current authority before an effect, and the reducer MUST NOT execute a callback or command.

### Requirement: Time-input verification

r[time_input_model.verification] The migration MUST publish inventory, policy, model, reducer, projection, semantics, adapter, boundary, focused package, lint, and dependency evidence.

#### Scenario: One adapter cannot prove convergence

r[time_input_model.verification.scenario]
- GIVEN pure tests or one adapter passes
- WHEN shared status is evaluated
- THEN the family MUST remain incomplete until both adapters and negative transition behavior have direct evidence.
