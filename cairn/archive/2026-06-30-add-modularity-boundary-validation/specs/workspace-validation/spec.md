# Workspace Validation Specification Delta

## Purpose

Adds a named validation evidence profile for modularity refactors and functional-core / imperative-shell boundaries.

## Requirements

### Requirement: Modularity boundary validation profile
r[workspace_validation.modularity_boundary_profile] The system SHOULD provide a documented modularity boundary validation profile for non-trivial refactors that split large files, extract shared contracts, or move behavior across crate/module seams, including changed modules, pure-core boundaries, imperative-shell boundaries, public API stability, tests, focused commands, and blockers.

#### Scenario: Refactor evidence names the seam
r[workspace_validation.modularity_boundary_profile.scenario]
- GIVEN a maintainer splits a large module or extracts a shared contract
- WHEN they record validation evidence
- THEN the evidence names the old responsibility mix, new module seams, pure functions or reducers, shell-owned side effects, public imports preserved or migrated, positive and negative tests, focused commands, and any blocker with next action.

### Requirement: Functional core and shell evidence
r[workspace_validation.functional_core_shell_evidence] The system MUST distinguish pure core modules from imperative shell modules in modularity evidence, and MUST report or reject pure modules that introduce renderer, filesystem, process, terminal, browser, clock, environment, network, or async runtime dependencies without an explicit reviewed exception.

#### Scenario: Pure module dependency drift is visible
r[workspace_validation.functional_core_shell_evidence.scenario]
- GIVEN a modularity refactor claims that a reducer, layout helper, validator, projection, or shared contract is pure
- WHEN dependency-direction evidence or a focused check inspects the module
- THEN renderer and I/O dependencies are absent or a reviewed exception names the dependency, reason, scope, and next action.

### Requirement: Module hotspot inventory
r[workspace_validation.module_hotspot_inventory] The system SHOULD maintain a module hotspot inventory for large or mixed-responsibility files, including file path, owner crate, approximate responsibility mix, current tests, recommended seam, validation scope, blocker, and next action.

#### Scenario: Hotspot has actionable classification
r[workspace_validation.module_hotspot_inventory.scenario]
- GIVEN a file is large, hard to test, or mixes model, reducer, layout, rendering, shell, and evidence responsibilities
- WHEN the hotspot inventory is updated
- THEN the row classifies the reason for modularization, the recommended seam, the smallest validation command, and whether the item is ready, blocked, accepted, or deferred.

### Requirement: Modularity negative checks
r[workspace_validation.modularity_negative_checks] The system MUST pair extracted module seams with negative tests or documented negative validation for invalid routes, malformed models, duplicate identifiers, disabled actions, impossible geometry, missing adapters, unsupported operations, and empty required collections when those cases are in scope.

#### Scenario: New seam fails closed
r[workspace_validation.modularity_negative_checks.scenario]
- GIVEN a refactor extracts a reducer, layout helper, router, adapter, or shared contract behind a new module seam
- WHEN invalid input, impossible geometry, missing adapter data, duplicate IDs, disabled actions, unsupported operations, or empty required collections reach that seam
- THEN tests or validation evidence show deterministic diagnostics or safe no-op behavior and unchanged accepted state.
