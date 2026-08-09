# Performance Evidence Specification

## Purpose

Defines the `performance-evidence` capability.

## Requirements

### Requirement: Performance scenario inventory

r[performance_evidence.scenario_inventory] The project MUST maintain a bounded inventory of user-relevant pure, terminal, collection, editor, starter, and browser performance scenarios.

#### Scenario: Inventory rejects meaningless coverage

r[performance_evidence.scenario_inventory.scenario]
- GIVEN a scenario lacks a fixed dataset, user action, output oracle, work bound, or evidence role
- WHEN the inventory is checked
- THEN the scenario MUST fail and MUST NOT count toward performance coverage.

### Requirement: Measurement protocol

r[performance_evidence.measurement_protocol] Each elapsed benchmark MUST declare its build profile, warm-up, samples, statistic, dispersion limit, timeout, runner, tools, source identity, and path-independent artifact identity.

#### Scenario: Noisy or host-path-dependent run is blocked

r[performance_evidence.measurement_protocol.scenario]
- GIVEN a run has insufficient samples, excessive dispersion, stale tools, timeout, changed semantic output, or host paths in its artifact identity
- WHEN the result is evaluated
- THEN it MUST be blocked or failed and MUST NOT publish a passing timing receipt.

### Requirement: Pure-core baseline

r[performance_evidence.pure_core_baseline] The project MUST measure selected Ratcore transitions, replay scripts, and collection materialization with fixed inputs, operation counts, and output hashes.

#### Scenario: Pure result and timing remain distinct

r[performance_evidence.pure_core_baseline.scenario]
- GIVEN a pure benchmark completes
- WHEN its report is generated
- THEN semantic output identity and execution measurements MUST appear as separate evidence fields with separate failure reasons.

### Requirement: Linux terminal baseline

r[performance_evidence.terminal_baseline] The project MUST measure selected Ratatui shell, table, tree, editor, and starter paths under fixed Linux terminal geometry and release settings.

#### Scenario: Terminal benchmark maps to accepted work

r[performance_evidence.terminal_baseline.scenario]
- GIVEN idle, accepted redraw, resize, large collection, and text-input scenarios
- WHEN the benchmark runs
- THEN each sample MUST identify accepted work and MUST NOT count rejected setup, failed rendering, or terminal restoration errors as success.

### Requirement: Browser baseline

r[performance_evidence.browser_baseline] The project MUST measure release-bundle startup, first accepted render, and representative interaction on the exact maintained Chromium runner with a content-sensitive bundle identity that is stable across checkout and target paths.

#### Scenario: Browser marker and stable bundle identity are required

r[performance_evidence.browser_baseline.scenario]
- GIVEN the same source and tools build in two clean checkout paths
- WHEN browser timing evidence is evaluated
- THEN both builds MUST have one exact bundle identity, and each measured run MUST contain the accepted render or interaction marker.

### Requirement: Reviewed regression budgets

r[performance_evidence.regression_budgets] Each gated scenario MUST have a reviewed ceiling, rationale, baseline identity, and explicit update process.

#### Scenario: Baseline cannot update itself

r[performance_evidence.regression_budgets.scenario]
- GIVEN a run is noisy, undersampled, stale, timed out, or over budget
- WHEN validation completes
- THEN it MUST preserve the accepted baseline and require an explicit reviewed change before any ceiling increases.

### Requirement: Performance verification

r[performance_evidence.verification] Performance evidence MUST include scenario freshness, semantic oracles, repeated measurements, failure seeds, dependency boundaries, and exact claim limits.

#### Scenario: Performance claim stays local

r[performance_evidence.verification.scenario]
- GIVEN a Linux or exact Chromium performance profile passes
- WHEN results are published
- THEN they MUST NOT imply other operating systems, browsers, devices, build profiles, downstream applications, or superiority over another framework.
