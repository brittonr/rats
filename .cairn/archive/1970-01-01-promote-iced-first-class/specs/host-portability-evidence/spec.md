# Host Portability Evidence Specification Delta

## Purpose

Keeps Iced receipts attached to the exact cells they were produced on now that Iced is a maintained target.

## MODIFIED Requirements

### Requirement: Aggregate support fails closed by evidence grade

r[host_portability_evidence.claims] A package-profile/target cell MAY be supported only when every evidence grade required by its role passes; failed, partial, unsupported, blocked, missing, skipped, simulated, cross-compiled-only, experimental, or stale facts MUST remain visible and MUST NOT be collapsed into support.

#### Scenario: Iced evidence cannot satisfy another native path

r[host_portability_evidence.claims.scenario]
- GIVEN the Linux Iced compile, replay, semantic, visual, and native-smoke evidence passes
- WHEN native portability is evaluated per exact target and windowing path
- THEN those receipts MUST remain attached only to the Iced Linux x86_64 cells they were produced on and MUST NOT satisfy Ratcore, Subwayrat terminal, Meteorite native DOM, an Iced Wayland, Windows, or macOS cell, or any global support cell.
