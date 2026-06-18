# Workspace Validation Specification Delta

## Purpose

Extends workspace validation with evidence expectations for package-scoped Octet and TigerStyle quality drains.

## Requirements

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
