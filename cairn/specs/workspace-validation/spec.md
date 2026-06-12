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
