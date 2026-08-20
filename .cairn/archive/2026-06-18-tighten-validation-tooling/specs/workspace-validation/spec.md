# Workspace Validation Specification Delta

## Purpose

Extends workspace validation with named tooling profiles, concise evidence receipts, and deterministic prerequisite diagnostics.

## Requirements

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
