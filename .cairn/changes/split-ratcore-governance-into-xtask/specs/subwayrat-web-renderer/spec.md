# Subwayrat Web Renderer Specification Delta

## Purpose

Names the new owner of fixture validation and parity/evidence policy while
keeping renderer evidence used by one library library-local.

## MODIFIED Requirements

### Requirement: Functional fixture renderer boundary

r[subwayrat_web_renderer.functional_fixture_boundary] Ratatui buffers, `Frame`, Ratzilla types, browser handles, render loops, implementation registries, and physical event objects MUST remain in Subwayrat renderer/shell packages; Ratcore MAY own only deterministic fixture data, identities, reducers, projections, and diagnostics, while fixture validation and parity or evidence policy MAY live in the unpublished `rats-verify` crate and renderer evidence types used by one library MUST remain library-local.

#### Scenario: New fixture does not widen Ratcore authority

r[subwayrat_web_renderer.functional_fixture_boundary.scenario]
- GIVEN another widget is admitted to the browser showcase
- WHEN dependencies and public APIs are inspected
- THEN no renderer/browser/native terminal type or retained callback may enter Ratcore, and application effects MUST remain separately authorized by the owning shell.
