# Consumer Application Testing Specification Delta

## Purpose

Defines a bounded test kit for applications that use typed Rats transitions and renderer-owned shells.

## ADDED Requirements

### Requirement: Bounded test target contract

r[consumer_app_testing.target_contract] The test kit MUST drive an application through typed adapters without owning production state, effects, renderers, or private fields.

#### Scenario: Adapter exposes only approved facts

r[consumer_app_testing.target_contract.scenario]
- GIVEN an application supplies a test adapter
- WHEN the test kit reads its projection
- THEN it MUST receive bounded typed facts and MUST NOT require reflection, dynamic values, callbacks, renderer handles, or complete-model serialization.

### Requirement: Controlled headless driver

r[consumer_app_testing.controlled_driver] The test kit MUST drive messages, logical input, resize, ticks, effect outcomes, source closure, and shutdown from explicit test data.

#### Scenario: Driver requires no ambient source

r[consumer_app_testing.controlled_driver.scenario]
- GIVEN a finite test script and initial application state
- WHEN the headless driver runs
- THEN it MUST process each step deterministically without a terminal, browser, clock, filesystem, process, network, environment, or executor.

### Requirement: Deterministic waits

r[consumer_app_testing.waits] The test kit MUST evaluate waits over supplied transition history with explicit predicates and a finite step budget.

#### Scenario: Unmet wait fails without sleeping

r[consumer_app_testing.waits.scenario]
- GIVEN no supplied transition satisfies a wait
- WHEN the step budget ends
- THEN the wait MUST return a stable diagnostic, preserve accepted state, and MUST NOT sleep or poll an ambient source.

### Requirement: Typed assertions and reports

r[consumer_app_testing.assertions] The test kit MUST support typed assertions for state, effects, diagnostics, invalidation, focus, and semantic projections.

#### Scenario: Failed assertion identifies the step

r[consumer_app_testing.assertions.scenario]
- GIVEN an observed typed fact differs from the expected fact
- WHEN assertion evaluation fails
- THEN the report MUST name the script, step, assertion class, and bounded expected and observed summaries without private content.

### Requirement: Role-separated snapshots

r[consumer_app_testing.snapshots] The test kit MUST keep state, semantic, Ratatui-cell, Meteorite-projection, and mounted-runtime evidence roles distinct.

#### Scenario: Pure snapshot cannot claim runtime delivery

r[consumer_app_testing.snapshots.scenario]
- GIVEN a deterministic state or renderer projection snapshot passes
- WHEN evidence is published
- THEN it MUST NOT claim mounted browser, terminal, hardware input, accessibility, effect execution, or visual parity.

### Requirement: Application adoption

r[consumer_app_testing.application_adoption] The Linux starter and one maintained showcase flow MUST use the consumer test kit before it becomes the preferred path.

#### Scenario: Two applications use accepted and rejected scripts

r[consumer_app_testing.application_adoption.scenario]
- GIVEN the starter and `rat-showcase` adapters
- WHEN their focused tests run
- THEN each MUST execute one accepted multi-step script and one rejected or boundary script through the public test API.

### Requirement: Consumer test-kit verification

r[consumer_app_testing.verification] The test kit MUST have self-test, consumer, malformed-input, snapshot, privacy, dependency, and Linux validation evidence.

#### Scenario: Test-kit completion stays bounded

r[consumer_app_testing.verification.scenario]
- GIVEN the focused test-kit profile passes
- WHEN completion is reported
- THEN it MUST NOT replace exact browser or PTY receipts and MUST NOT claim Windows or macOS support.
