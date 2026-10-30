# Showcase Fixtures Specification Delta

## Purpose

Gives every built-in fixture an honest Iced cell in the maintained fixture scope.

## MODIFIED Requirements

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
