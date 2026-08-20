# Workspace Validation Specification

## Purpose

Defines root-level validation ergonomics for the unified Rats workspace.

## Requirements

### Requirement: Root validation entrypoint
r[workspace_validation.root_entrypoint] The system SHOULD provide a root-owned validation entrypoint that supplies a Rust toolchain when host `cargo` is unavailable and runs package-scoped checks from the unified workspace root.

#### Scenario: Maintainer runs focused root checks
r[workspace_validation.root_entrypoint.scenario]
- GIVEN a maintainer is in the Rats repository root without host `cargo`
- WHEN they use the documented validation entrypoint
- THEN they can run focused checks for root workspace packages without entering subproject directories.

### Requirement: Validation diagnostics
r[workspace_validation.root_entrypoint_diagnostics] The system MUST report missing toolchain, unsupported package labels, and failed package checks with explicit diagnostics rather than silently succeeding.

#### Scenario: Unsupported package check fails clearly
r[workspace_validation.root_entrypoint_diagnostics.scenario]
- GIVEN a maintainer requests a package label that the validation entrypoint does not support
- WHEN validation runs
- THEN it exits with a diagnostic naming the unsupported package label and the supported labels.

### Requirement: Showcase package checks
r[workspace_validation.showcase_checks] The system SHALL document the reliable check path for `rat-showcase` and `met-showcase`, including any known blockers in legacy subproject flakes or root workspace dependency artifact handling.

#### Scenario: Showcase checks have named evidence
r[workspace_validation.showcase_checks.scenario]
- GIVEN a showcase package is changed
- WHEN focused validation is run
- THEN the maintainer can cite the exact command, result, and any known blocker instead of relying on ambiguous root build behavior.

### Requirement: Rustc wrapper isolation
r[workspace_validation.rustc_wrapper_isolation] The root validation entrypoint MUST run package-scoped Cargo commands in a wrapper-free validation target directory and without inheriting ambient rustc wrapper configuration unless the wrapper is explicitly selected by the validation entrypoint.

#### Scenario: Rat showcase validation ignores broken inherited sccache wrapper
r[workspace_validation.rustc_wrapper_isolation.scenario]
- GIVEN the selected devshell exports a rustc wrapper that can emit missing dependency artifact diagnostics while Cargo exits successfully
- WHEN a maintainer runs `./tools/check-workspace.sh rat-showcase`
- THEN the validation entrypoint clears the inherited wrapper for that Cargo command and reports a clean success only when Cargo output contains no missing extern-location diagnostics.

### Requirement: Quality drain evidence
r[workspace_validation.quality_drain_evidence] The system SHOULD record each Octet or TigerStyle quality drain with the package name, baseline command and result, finding classes addressed, behavior-preserving tests added or updated, post-change command and result, and any remaining blocker with an explicit next action.

#### Scenario: Package drain has auditable evidence
r[workspace_validation.quality_drain_evidence.scenario]
- GIVEN a maintainer selects a crate for Octet or TigerStyle cleanup
- WHEN the drain is implemented
- THEN the workspace records the baseline evidence, findings addressed, positive and negative test coverage, post-change validation result, and unresolved blockers without relying on memory or commit history alone.

### Requirement: Focused static quality gates
r[workspace_validation.focused_quality_gates] The system MUST provide deterministic package-scoped validation commands for static quality cleanup and MUST fail loudly when a requested package label, quality profile, or command prerequisite is unsupported.

#### Scenario: Unsupported quality drain target fails clearly
r[workspace_validation.focused_quality_gates.scenario]
- GIVEN a maintainer requests a quality drain command for an unsupported package label or missing prerequisite
- WHEN the validation entrypoint evaluates the request
- THEN it exits with a diagnostic naming the unsupported label or prerequisite and the supported focused quality commands.

### Requirement: Named validation tooling profiles
r[workspace_validation.tooling_profiles] The system MUST provide documented named validation profiles for metadata checks, focused package checks, showcase checks, formatting checks, and static quality gates, with each profile mapping to an exact command and supported package labels.

#### Scenario: Contributor discovers supported validation profiles
r[workspace_validation.tooling_profiles.scenario]
- GIVEN a contributor needs to validate a workspace change
- WHEN they inspect the validation documentation or wrapper help output
- THEN they can identify supported profile names, supported package labels, exact commands, and expected evidence without reading wrapper implementation details.

### Requirement: Validation evidence receipts
r[workspace_validation.validation_receipts] The system SHOULD record concise validation evidence for focused checks, including profile name, package or workspace scope, command, result, relevant blocker, and documentation location.

#### Scenario: Validation evidence is easy to cite
r[workspace_validation.validation_receipts.scenario]
- GIVEN a focused validation check passes, fails, or is blocked by a known prerequisite
- WHEN evidence is recorded for a Cairn task or workspace note
- THEN the record names the profile, scope, command, result, blocker if any, and where maintainers can find details.

### Requirement: Validation prerequisite diagnostics
r[workspace_validation.prerequisite_diagnostics] The system MUST fail validation requests with deterministic diagnostics when a profile, package label, toolchain, pre-commit hook, Octet runner, or devshell prerequisite is unsupported or unavailable.

#### Scenario: Missing prerequisite fails loudly
r[workspace_validation.prerequisite_diagnostics.scenario]
- GIVEN a contributor requests a validation profile whose package label, toolchain, hook, runner, or devshell prerequisite is unavailable
- WHEN the validation wrapper evaluates the request
- THEN it exits non-successfully with a diagnostic naming the missing prerequisite, requested profile, requested scope, and supported alternatives.

### Requirement: Known-good command matrix
r[workspace_validation.known_good_command_matrix] The system MUST maintain a documented root validation matrix that maps each supported workspace, package, showcase, formatting, and quality profile to its exact command, expected evidence, known blockers, and unsupported-label diagnostic behavior.

#### Scenario: Maintainer selects the smallest reliable gate
r[workspace_validation.known_good_command_matrix.scenario]
- GIVEN a maintainer changes Ratcore, Subwayrat, Meteorite, showcase code, or validation tooling
- WHEN they consult the root validation matrix
- THEN they can identify the smallest supported command profile, expected output evidence, and any known blocker without relying on memory or stale subproject instructions.

### Requirement: Baseline stability evidence
r[workspace_validation.baseline_stability_evidence] The system SHALL record baseline and post-change evidence for workspace stabilization changes, including metadata checks, focused package checks, formatting status, prerequisite diagnostics, and any intentionally deferred blocker.

#### Scenario: Pre-existing drift is separated from regressions
r[workspace_validation.baseline_stability_evidence.scenario]
- GIVEN a stabilization change touches workspace manifests, validation scripts, or command documentation
- WHEN baseline and post-change checks run
- THEN the evidence identifies which failures were pre-existing, which checks passed after the change, and which blockers remain with explicit next actions.

### Requirement: Full mouse support validation profile
r[workspace_validation.full_mouse_support_profile] The system SHOULD expose a repository-owned validation profile or documented validation row for full mouse support that covers shared pointer tests, renderer adapter tests, docking drag/resize tests, replay fixtures, Subwayrat web smoke, terminal/native smoke where practical, Meteorite adapter/component checks, diagnostics, and Cairn gates.

#### Scenario: Validation profile separates unsupported backend capability from failure
r[workspace_validation.full_mouse_support_profile.scenario]
- GIVEN a full mouse support validation run encounters a terminal or browser backend capability that is unavailable in the current environment
- WHEN validation records the result
- THEN it distinguishes unavailable backend capability, repository test failure, unsupported surface, and complete support with explicit evidence and next action fields.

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
