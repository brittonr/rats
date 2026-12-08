# Deterministic Simulation Hooks Specification Delta

## Purpose

Names the post-split owner of the simulation runtime and replay evidence policy
that Ratcore no longer provides.

## MODIFIED Requirements

### Requirement: Dependency and renderer boundary

r[deterministic_simulation_hooks.boundary] Default root metadata, Ratcore, reusable Subwayrat crates, reusable Meteorite crates, and ordinary renderer builds MUST NOT require a sibling ChaosControl checkout, VM/VMM/explorer/evidence crates, guest mount/runtime setup, ChaosControl transport handles, or AGPL dependencies; clocks, RNGs, executors, physical input, and external I/O MUST remain shell/adapter owned. Ratcore MUST NOT export `deterministic_simulation`, the evidence-classified items of `interaction_replay`, or their evidence builders; the deterministic simulation runtime, including the seeded scheduler and shrinker, MUST live in `rats-sim`, the replay and evidence policy MUST live in the unpublished `rats-verify` crate, and Ratcore MUST retain only the kernel `hash::blake3_hex` hashing contract used by evidence tooling, with neither crate re-exported or aliased from Ratcore under an old module name.

#### Scenario: Default build is independent of ChaosControl

r[deterministic_simulation_hooks.boundary.scenario]
- GIVEN `../chaoscontrol` is absent and no deterministic-simulation feature or compatibility command is selected
- WHEN root metadata and normal focused checks run
- THEN dependency resolution and public APIs MUST remain valid, provider-neutral no-op behavior MUST remain available, no ChaosControl SDK or transport type may leak into Ratcore models, reducers, effects, projections, or renderer component props, and Ratcore MUST expose no simulation or replay evidence module.
