# Rats Sim Specification Delta

## Purpose

Defines `rats-sim`, the reusable deterministic simulation, property-testing, and trace-shrinking harness for pure TEA reducers.

## ADDED Requirements

### Requirement: Simulation crate boundary

r[rats_sim.crate_boundary] `rats-sim` MUST depend only on Ratcore and `blake3`, MUST NOT depend on any renderer, terminal, browser, Iced, Android, or downstream application crate, and MUST NOT define a trait that applications or renderers implement as their runtime; subjects MUST be supplied as consumer-built values.

#### Scenario: A renderer dependency is rejected

r[rats_sim.crate_boundary.scenario]
- GIVEN a probe that adds `ratatui` or `iced` to `rats-sim`
- WHEN `cargo xtask hygiene` runs
- THEN it MUST fail naming `rats-sim` and the dependency.

### Requirement: Deterministic interleaving

r[rats_sim.interleaving] The scheduler MUST interleave consumer messages, effect completion, failure, cancellation, and supersession, virtual clock advances, and consumer-declared lifecycle facts using only a seeded generator, MUST record every decision as a choice sequence, and the same subject and choice sequence MUST produce a byte-identical observation trace.

#### Scenario: Replaying choices reproduces the run

r[rats_sim.interleaving.scenario]
- GIVEN a run with seed S that produces choice sequence C and trace T
- WHEN C is replayed without S, twice
- THEN both replays MUST produce T byte for byte, and changing one choice MUST change the trace hash or be reported as an equivalent choice.

### Requirement: Effect lifecycle is explicit

r[rats_sim.effect_lifecycle] Effects returned by a transition MUST enter a pending ledger tagged with the issuing generation, MUST resolve only through scheduler choices, MUST re-enter the subject only as messages, and stale-generation completions MUST be delivered so the subject's rejection is observable.

#### Scenario: A superseded effect completes late

r[rats_sim.effect_lifecycle.scenario]
- GIVEN two effects issued at generations 1 and 2 for the same slot
- WHEN the scheduler completes generation 2 and then generation 1
- THEN generation 1's completion MUST be delivered as a message and the trace MUST record the subject's rejection without changing accepted state.

### Requirement: Per-transition invariants

r[rats_sim.invariants] Invariants MUST have stable IDs, MUST be evaluated after every accepted and rejected transition, and the first violation MUST stop the run and report step index, invariant ID, and the full choice sequence.

#### Scenario: A violated invariant stops the run

r[rats_sim.invariants.scenario]
- GIVEN an invariant that fails at step 7 of a run
- WHEN the run executes
- THEN no step after 7 MUST execute and the report MUST name step 7, the invariant ID, and the choices up to step 7.

### Requirement: Shrinking to a minimal replay fixture

r[rats_sim.shrinking] On violation, the harness MUST shrink the choice sequence under an explicit budget while requiring the same invariant ID to fail, and MUST emit a versioned text fixture with schema version, subject identity, choices, expected invariant ID, and BLAKE3 of the observation trace; an exhausted budget MUST be reported and still emit the best fixture found.

#### Scenario: A shrunk fixture is minimal and stable

r[rats_sim.shrinking.scenario]
- GIVEN a planted bug reachable only after a pause, a pending seek, and a late completion
- WHEN the harness finds and shrinks a failing run
- THEN removing any single remaining choice chunk MUST make the fixture pass or fail a different invariant, and replaying the fixture MUST reproduce its recorded hash.

### Requirement: Replay fixtures fail closed

r[rats_sim.fixture_drift] Replaying a fixture MUST fail with a stable diagnostic when the schema version, subject identity, expected invariant, or trace hash differs, and MUST NOT rewrite the fixture outside an explicit `cargo xtask bless` invocation.

#### Scenario: A changed subject invalidates a fixture

r[rats_sim.fixture_drift.scenario]
- GIVEN a checked fixture and a subject whose observation changes for the same choices
- WHEN the fixture is replayed in a test
- THEN the test MUST fail naming the fixture and the hash difference, and the file MUST be unchanged.

### Requirement: Existing simulation and replay evidence moves intact

r[rats_sim.migration] `deterministic_simulation` and the replay runner of `interaction_replay` MUST move from Ratcore to `rats-sim` by clean cutover with no Ratcore re-export, and every checked hash in `docs/interaction-replay-fixtures.md` and `docs/generated/simulation/` MUST be identical after the move.

#### Scenario: Pilot hashes survive the move

r[rats_sim.migration.scenario]
- GIVEN the simulation probe BLAKE3 `6fdf8fe05c927c7daa40469f81c2559ea1f1d5a2aa505daff977f793797c0d0e` and the replay state hashes before the move
- WHEN the moved pilot and replay scripts run from `rats-sim`
- THEN each hash MUST be unchanged and `ratcore` MUST no longer export `deterministic_simulation`.

### Requirement: Simulation evidence keeps its role

r[rats_sim.evidence_role] Simulation, shrink, and replay outputs MUST be classified as deterministic-simulation evidence and MUST NOT satisfy native runtime, device, visual, browser runtime, or host-portability grades.

#### Scenario: A simulation receipt cannot fill a native cell

r[rats_sim.evidence_role.scenario]
- GIVEN a passing simulation receipt for a subject
- WHEN it is offered as a native-runtime-smoke receipt to the host-portability matrix
- THEN the matrix MUST reject it and leave the cell missing or stale.
