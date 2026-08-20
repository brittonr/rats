# Workspace Validation Specification Delta

## Purpose

Defines root-level validation ergonomics for the unified Rats workspace.

## Requirements

### Requirement: Rustc wrapper isolation
r[workspace_validation.rustc_wrapper_isolation] The root validation entrypoint MUST run package-scoped Cargo commands in a wrapper-free validation target directory and without inheriting ambient rustc wrapper configuration unless the wrapper is explicitly selected by the validation entrypoint.

#### Scenario: Rat showcase validation ignores broken inherited sccache wrapper
r[workspace_validation.rustc_wrapper_isolation.scenario]
- GIVEN the selected devshell exports a rustc wrapper that can emit missing dependency artifact diagnostics while Cargo exits successfully
- WHEN a maintainer runs `./tools/check-workspace.sh rat-showcase`
- THEN the validation entrypoint clears the inherited wrapper for that Cargo command and reports a clean success only when Cargo output contains no missing extern-location diagnostics.
