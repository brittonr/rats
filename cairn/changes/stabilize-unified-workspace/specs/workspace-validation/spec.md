# Workspace Validation Specification Delta

## Purpose

Extends workspace validation with an auditable root stabilization matrix and baseline evidence expectations.

## Requirements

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
