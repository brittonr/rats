# Workspace Hygiene Specification Delta

## Purpose

Defines cleanup inventory and consistency expectations for the combined Rats workspace.

## Requirements

### Requirement: Workspace hygiene inventory
r[workspace_hygiene.inventory] The system MUST publish a deterministic workspace hygiene inventory for TODO/FIXME notes, stale split-workspace instructions, old package names, dependency anomalies, outdated validation commands, accepted compatibility files, blockers, and next actions.

#### Scenario: Cleanup finding is classified before mutation
r[workspace_hygiene.inventory.scenario]
- GIVEN a maintainer discovers a TODO, stale instruction, legacy subproject file, package-name reference, dependency anomaly, or validation command drift
- WHEN the hygiene inventory is updated
- THEN the finding is classified as accepted compatibility, actionable cleanup, blocked, or follow-up Cairn work with evidence path and next action.

### Requirement: Workspace dependency consistency
r[workspace_hygiene.dependency_consistency] The system SHALL reject or report reintroduced SSH `ratcore` dependencies, duplicate showcase package names, stale root workspace instructions, and dependency declarations that contradict the unified workspace contract.

#### Scenario: Known dependency regression is visible
r[workspace_hygiene.dependency_consistency.scenario]
- GIVEN a manifest or document reintroduces an SSH `ratcore` dependency, an old duplicate showcase package name, or an instruction that bypasses the root workspace contract
- WHEN hygiene validation or review checks run
- THEN the issue is rejected or reported with deterministic diagnostics naming the file, pattern, and expected workspace convention.

### Requirement: Cleanup validation evidence
r[workspace_hygiene.cleanup_validation] The system MUST pair cleanup changes with before/after evidence, positive checks for accepted compatibility patterns, and negative checks for stale or forbidden patterns when source, manifest, or validation behavior changes.

#### Scenario: Cleanup preserves intentional compatibility
r[workspace_hygiene.cleanup_validation.scenario]
- GIVEN a cleanup pass touches docs, manifests, scripts, or crate source
- WHEN focused validation runs
- THEN evidence shows accepted compatibility files remain intentional, forbidden stale patterns are absent or reported, and any behavior-affecting change has positive and negative test coverage.
