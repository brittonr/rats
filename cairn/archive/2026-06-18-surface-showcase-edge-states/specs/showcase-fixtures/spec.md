# Showcase Fixtures Specification Delta

## Purpose

Extends showcase edge-case coverage with visible renderer projections.

## Requirements

### Requirement: Showcase edge-case projection
r[showcase_fixtures.edge_case_showcase_projection] The system SHALL expose selected validated edge-case fixture states in both `rat-showcase` and `met-showcase` parity surfaces, including state ID, label, kind, renderer visibility, expected diagnostics, and unsupported or hidden-state reasons.

#### Scenario: Edge states remain visible in showcases
r[showcase_fixtures.edge_case_showcase_projection.scenario]
- GIVEN the shared edge-case catalog validates selected fixture states
- WHEN a maintainer opens or tests the Subwayrat Parity tab or Meteorite Fixture Parity section
- THEN each surface names the selected edge states and keeps invalid, malformed, unsupported, or hidden renderer states visible through deterministic diagnostics or unsupported reasons.
