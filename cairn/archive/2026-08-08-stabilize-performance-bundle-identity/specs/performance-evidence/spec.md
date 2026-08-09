# Performance Evidence Specification Delta

## MODIFIED Requirements

### Requirement: Measurement protocol

r[performance_evidence.measurement_protocol] Each elapsed benchmark MUST declare its build profile, warm-up, samples, statistic, dispersion limit, timeout, runner, tools, source identity, and path-independent artifact identity.

#### Scenario: Noisy or host-path-dependent run is blocked

r[performance_evidence.measurement_protocol.scenario]
- GIVEN a run has insufficient samples, excessive dispersion, stale tools, timeout, changed semantic output, or host paths in its artifact identity
- WHEN the result is evaluated
- THEN it MUST be blocked or failed and MUST NOT publish a passing timing receipt.

### Requirement: Browser baseline

r[performance_evidence.browser_baseline] The project MUST measure release-bundle startup, first accepted render, and representative interaction on the exact maintained Chromium runner with a content-sensitive bundle identity that is stable across checkout and target paths.

#### Scenario: Browser marker and stable bundle identity are required

r[performance_evidence.browser_baseline.scenario]
- GIVEN the same source and tools build in two clean checkout paths
- WHEN browser timing evidence is evaluated
- THEN both builds MUST have one exact bundle identity, and each measured run MUST contain the accepted render or interaction marker.
