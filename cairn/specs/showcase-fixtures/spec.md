# Showcase Fixtures Specification

## Purpose

Defines the `showcase-fixtures` capability.

## Requirements

### Requirement: Shared showcase fixture schema
r[showcase_fixtures.schema] The system MUST define renderer-neutral showcase fixtures that describe component examples, input data, state variants, interaction controls, and expected renderer capabilities.

#### Scenario: Shared fixture describes a component state matrix
r[showcase_fixtures.schema.scenario]
- GIVEN a component with multiple visual or interactive states
- WHEN a shared showcase fixture is authored
- THEN the fixture records stable example IDs, state labels, input data, controls, and renderer support metadata without embedding renderer-specific code.

### Requirement: Showcase fixture renderer support
r[showcase_fixtures.renderer_support] The system SHALL allow `rat-showcase` and `met-showcase` to render supported shared fixtures while preserving renderer-specific presentation details.

#### Scenario: Both showcases render a shared fixture
r[showcase_fixtures.renderer_support.scenario]
- GIVEN a fixture marked as supported by both Subwayrat and Meteorite
- WHEN each showcase loads generated fixture data
- THEN both showcases render the same logical example, state names, and control descriptions through their own renderer shell.

### Requirement: Fixture validation diagnostics
r[showcase_fixtures.validation] The system MUST reject duplicate fixture IDs, malformed inputs, missing state definitions, and unsupported renderer declarations with deterministic diagnostics.

#### Scenario: Unsupported fixture does not disappear silently
r[showcase_fixtures.validation.scenario]
- GIVEN a fixture references a component family or renderer capability that is not implemented
- WHEN fixtures are validated or loaded
- THEN the system reports the unsupported fixture and reason instead of silently omitting it from coverage.

### Requirement: Showcase fixture coverage summary
r[showcase_fixtures.coverage] The system SHOULD publish a coverage summary that distinguishes shared, TUI-only, Meteorite-only, and unsupported showcase fixtures.

#### Scenario: Coverage highlights renderer gaps
r[showcase_fixtures.coverage.scenario]
- GIVEN the showcase fixture set contains shared and renderer-specific examples
- WHEN the coverage summary is generated
- THEN it lists each fixture's renderer support status and identifies missing implementations that block parity.

### Requirement: Fixture parity baseline
r[showcase_fixtures.parity_baseline] The system MUST publish a deterministic cross-renderer fixture parity baseline that names each selected fixture ID, component family, supported renderer labels, generated documentation target, snapshot evidence status, and explicit unsupported reasons.

#### Scenario: Parity matrix explains renderer support
r[showcase_fixtures.parity_baseline.scenario]
- GIVEN the shared fixture catalog contains representative Subwayrat and Meteorite examples
- WHEN the parity baseline is generated or validated
- THEN the output lists stable rows for shared, TUI-only, Meteorite-only, and intentionally unsupported fixture coverage without silently dropping gaps.

### Requirement: Fixture parity diagnostics
r[showcase_fixtures.parity_diagnostics] The system MUST reject parity baselines with duplicate fixture IDs, missing renderer labels, missing unsupported reasons, stale coverage rows, or references to fixtures that catalog validation rejects.

#### Scenario: Invalid parity row fails deterministically
r[showcase_fixtures.parity_diagnostics.scenario]
- GIVEN a parity baseline row references an unsupported renderer without an explanation
- WHEN parity validation runs
- THEN validation fails with a deterministic diagnostic naming the fixture ID, renderer label, and missing reason.

### Requirement: Fixture parity showcase surface
r[showcase_fixtures.parity_showcase] The system SHOULD expose fixture parity coverage in both Subwayrat and Meteorite showcases, including fixture IDs, families, renderer support, generated documentation targets, snapshot evidence status, and explicit unsupported reasons from shared parity data.

#### Scenario: Showcases display shared parity facts
r[showcase_fixtures.parity_showcase.scenario]
- GIVEN the shared fixture parity baseline validates
- WHEN a user opens the Subwayrat `Parity` tab or the Meteorite `Fixture Parity` section
- THEN the showcase displays the same fixture IDs, renderer support states, documentation targets, and evidence status using renderer-owned presentation.

### Requirement: Fixture parity showcase diagnostics
r[showcase_fixtures.parity_showcase_diagnostics] The system MUST surface deterministic diagnostics when the parity showcase data contains duplicate rows, missing renderer labels, stale coverage, unknown fixtures, or unsupported renderers without reasons.

#### Scenario: Invalid parity data remains visible
r[showcase_fixtures.parity_showcase_diagnostics.scenario]
- GIVEN invalid parity showcase data is built
- WHEN the summary helper validates the rows
- THEN it returns diagnostics naming the invalid fixture and issue instead of rendering a silently incomplete parity view.

### Requirement: Snapshot evidence status
r[showcase_fixtures.snapshot_evidence_status] The showcase fixture parity baseline MUST mark a shared renderer as complete only when checked-in snapshot artifacts and generated documentation evidence exist for that fixture/renderer pair.

#### Scenario: Chrome shell moves from pending to complete
r[showcase_fixtures.snapshot_evidence_status.scenario]
- GIVEN `chrome.shell` has checked-in `subwayrat-typst` and `meteorite-dom` snapshot artifacts with matching manifest hashes
- WHEN the parity summary is built for showcases
- THEN the `chrome.shell` row reports complete evidence for both renderers rather than pending artifacts.

### Requirement: Meteorite knowledge workflow parity
r[showcase_fixtures.meteorite_knowledge_parity] The system SHALL render the shared `knowledge.workflow` fixture in `met-showcase` from renderer-neutral fixture data, projecting graph, agenda, metadata, and diagnostic semantics into Meteorite-owned components without duplicating fixture definitions.

#### Scenario: Meteorite renders shared knowledge workflow
r[showcase_fixtures.meteorite_knowledge_parity.scenario]
- GIVEN the shared catalog contains the `knowledge.workflow` fixture with graph, agenda, metadata, and diagnostic state
- WHEN `met-showcase` builds its fixture parity surface
- THEN the Meteorite projection renders the same fixture ID, state labels, control descriptions, and logical workflow facts through Meteorite-owned UI components.

### Requirement: Meteorite parity evidence diagnostics
r[showcase_fixtures.meteorite_knowledge_parity_diagnostics] The system MUST keep unsupported reasons visible until Meteorite documentation and snapshot evidence are checked in, and MUST reject parity rows that mark `knowledge.workflow` complete when required evidence is missing, stale, or contradictory.

#### Scenario: Complete row without evidence fails
r[showcase_fixtures.meteorite_knowledge_parity_diagnostics.scenario]
- GIVEN the `knowledge.workflow` parity row marks Meteorite support as complete without matching generated documentation or snapshot evidence
- WHEN fixture parity validation runs
- THEN validation fails with deterministic diagnostics naming the fixture ID, renderer label, missing evidence role, and stale or unsupported declaration.
