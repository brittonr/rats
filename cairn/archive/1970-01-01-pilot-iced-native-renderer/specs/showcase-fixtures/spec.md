# Showcase Fixtures Specification Delta

## Purpose

Adds bounded Iced fixture coverage for the native renderer pilot.

## ADDED Requirements

### Requirement: Iced pilot fixture coverage

r[showcase_fixtures.iced_pilot] The experimental Iced fixture scope SHALL project shared `theme.tokens` and `chrome.shell` data and workspace-shell replay states through Iced-owned presentation, and SHALL mark no other fixture supported without adapter and evidence coverage.

#### Scenario: Iced fixture gaps remain visible

r[showcase_fixtures.iced_pilot.scenario]
- GIVEN the shared catalog and replay inventory include surfaces beyond the selected Iced pilot
- WHEN Iced coverage is validated or displayed
- THEN supported rows MUST cite Iced evidence, unsupported or missing rows MUST retain reasons and next actions, and fixture IDs, state labels, controls, action enablement, and diagnostics MUST come from shared data.