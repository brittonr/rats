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

### Requirement: Showcase edge-case catalog
r[showcase_fixtures.edge_case_catalog] The system SHOULD include named edge-case fixture states for selected high-value components, including happy path, empty data, boundary data, disabled actions, invalid input, malformed data, oversized content, and unsupported renderer capabilities where applicable.

#### Scenario: Component exposes normal and edge states
r[showcase_fixtures.edge_case_catalog.scenario]
- GIVEN a selected component has meaningful empty, boundary, disabled, invalid, malformed, oversized, or unsupported states
- WHEN its showcase fixture is authored
- THEN the fixture records stable state IDs, labels, input data, controls, expected diagnostics, renderer support metadata, and unsupported reasons for those states.

### Requirement: Showcase edge-case diagnostics
r[showcase_fixtures.edge_case_diagnostics] The system MUST reject edge-case fixtures with duplicate state IDs, missing expected diagnostics for invalid states, missing renderer support metadata, stale parity references, or unsupported renderer declarations without reasons.

#### Scenario: Invalid edge fixture fails before rendering
r[showcase_fixtures.edge_case_diagnostics.scenario]
- GIVEN an edge-case fixture declares malformed input or an unsupported renderer without the required diagnostic metadata
- WHEN fixture validation runs
- THEN validation fails with deterministic diagnostics naming the fixture ID, state ID, renderer label, and missing or invalid field.

### Requirement: Showcase edge smoke evidence
r[showcase_fixtures.showcase_smoke_evidence] The system SHALL record focused smoke evidence that `rat-showcase` and `met-showcase` expose selected valid edge states and keep invalid or unsupported states visible through deterministic diagnostics or unsupported reasons.

#### Scenario: Showcase smoke proves edge visibility
r[showcase_fixtures.showcase_smoke_evidence.scenario]
- GIVEN selected edge-case fixtures validate
- WHEN focused showcase checks or smoke paths run
- THEN the evidence names which valid edge states are visible, which invalid states fail closed, and which unsupported renderer states remain visible with reasons.

### Requirement: Showcase edge-case projection
r[showcase_fixtures.edge_case_showcase_projection] The system SHALL expose selected validated edge-case fixture states in both `rat-showcase` and `met-showcase` parity surfaces, including state ID, label, kind, renderer visibility, expected diagnostics, and unsupported or hidden-state reasons.

#### Scenario: Edge states remain visible in showcases
r[showcase_fixtures.edge_case_showcase_projection.scenario]
- GIVEN the shared edge-case catalog validates selected fixture states
- WHEN a maintainer opens or tests the Subwayrat Parity tab or Meteorite Fixture Parity section
- THEN each surface names the selected edge states and keeps invalid, malformed, unsupported, or hidden renderer states visible through deterministic diagnostics or unsupported reasons.

### Requirement: Browser showcase catalog
r[showcase_fixtures.browser_showcase_catalog] The system SHALL define a renderer-neutral browser showcase catalog that lists web-capable showcase entries with stable entry IDs, renderer labels, package names, crate paths, launch commands, bundle commands, validation profile labels, supported fixture IDs, evidence links, and unsupported reasons where applicable.

#### Scenario: Catalog names available browser showcases
r[showcase_fixtures.browser_showcase_catalog.scenario]
- GIVEN the repository contains Meteorite and Subwayrat browser showcase shells
- WHEN the built-in browser showcase catalog is built
- THEN it lists entries for `met-showcase` and `rat-ratzilla`, names their renderer labels, includes supported fixture IDs from shared showcase data, and points to validation or evidence documentation.

#### Scenario: Invalid catalog fails deterministically
r[showcase_fixtures.browser_showcase_catalog.validation]
- GIVEN a browser showcase catalog has duplicate entry IDs, a missing renderer label, a missing launch or bundle command, a complete evidence status without validation links, or an unsupported row without a reason
- WHEN catalog validation runs
- THEN it returns deterministic diagnostics naming the entry ID, field, and missing or inconsistent evidence instead of silently dropping the row.

### Requirement: Browser showcase surface
r[showcase_fixtures.browser_showcase_surface] The system SHOULD expose a repo-owned browser showcase landing surface backed by the browser showcase catalog, allowing users to discover Meteorite web and Subwayrat Ratzilla web showcase targets without knowing internal crate paths.

#### Scenario: Landing surface displays catalog facts
r[showcase_fixtures.browser_showcase_surface.scenario]
- GIVEN the browser showcase catalog validates
- WHEN the browser showcase landing surface is rendered or generated
- THEN it displays each catalog entry's title, renderer label, package path, supported fixture IDs, launch command, validation profile, evidence status, and unsupported reasons using the shared catalog data.

#### Scenario: Landing surface keeps gaps visible
r[showcase_fixtures.browser_showcase_surface.validation]
- GIVEN a catalog entry has missing browser tooling, unsupported native-only behavior, incomplete smoke evidence, or a fixture unsupported by a renderer
- WHEN the landing surface renders the catalog
- THEN the row remains visible with a deterministic diagnostic or unsupported reason rather than being omitted or marked complete.

### Requirement: Scoped fixture renderer policy

r[showcase_fixtures.renderer_scope_policy] Fixture support, parity baselines, coverage gaps, and generic showcase summaries MUST derive required renderer-family cells from an explicit renderer policy scope and MUST keep supported, unsupported, and missing cells visible for every family in that scope.

#### Scenario: Three-family coverage remains truthful

r[showcase_fixtures.renderer_scope_policy.scenario]
- GIVEN a fixture policy scope contains Subwayrat, Meteorite, and a third family, including the default scope with Iced
- WHEN fixture coverage is validated and summarized
- THEN all three cells MUST be represented in deterministic order, unsupported cells MUST include reasons, missing cells MUST produce diagnostics, and the existing two-family compatibility view MUST NOT be used as the source of truth.

### Requirement: Iced fixture coverage

r[showcase_fixtures.iced_pilot] The maintained Iced fixture scope SHALL project shared `theme.tokens`, `chrome.shell`, and `dialog.basic` data and workspace-shell replay states through Iced-owned presentation, SHALL give every other built-in fixture an unsupported or missing Iced cell with a reason and next action, and SHALL mark no fixture supported without adapter and evidence coverage.

#### Scenario: Iced fixture gaps remain visible

r[showcase_fixtures.iced_pilot.scenario]
- GIVEN the shared catalog and replay inventory include surfaces beyond the supported Iced set
- WHEN Iced coverage is validated or displayed
- THEN supported rows MUST cite Iced evidence including a visual capture, unsupported or missing rows MUST retain reasons and next actions, the shared catalog's Iced cells MUST agree with the Iced package coverage, and fixture IDs, state labels, controls, action enablement, and diagnostics MUST come from shared data.
