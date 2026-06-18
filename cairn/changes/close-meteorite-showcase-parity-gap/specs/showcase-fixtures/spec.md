# Showcase Fixtures Specification Delta

## Purpose

Extends shared showcase fixture parity so the knowledge workflow closes its Meteorite support gap with evidence-backed renderer parity.

## Requirements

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
