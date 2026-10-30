# Downstream Application Authority Specification Delta

## Purpose

Names the Iced checks without the experimental pilot framing.

## MODIFIED Requirements

### Requirement: Reusable Rats dependency boundary

r[downstream_authority.dependency_boundary] Ratcore and reusable Rats default packages MUST NOT depend on Tile or another downstream application, import downstream core/protocol/storage/effect types, require a sibling checkout, or generate downstream authority types; downstream adaptation belongs in the downstream frontend edge.

#### Scenario: Rats builds without downstream checkout

r[downstream_authority.dependency_boundary.scenario]
- GIVEN Tile and every optional downstream source are absent
- WHEN normal Rats metadata, Ratcore, Subwayrat, Meteorite, Iced, and selected workspace checks run
- THEN dependency resolution and public APIs MUST remain valid and no generated file, build script, environment lookup, or hidden path MAY require the downstream application.
