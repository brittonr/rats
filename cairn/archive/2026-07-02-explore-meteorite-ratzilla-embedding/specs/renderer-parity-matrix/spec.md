# Renderer Parity Matrix Specification Delta

## Purpose

Adds parity rows for Meteorite-hosted Ratzilla surfaces so interop evidence is visible without confusing embedded terminal rendering with native Meteorite DOM component parity.

## Requirements

### Requirement: Embedded Ratzilla surface rows
r[renderer_parity_matrix.embedded_ratzilla_surface_rows] The system MUST publish renderer parity rows for Meteorite-hosted Ratzilla surfaces, including stable feature ID, feature family, shared core owner, Subwayrat terminal status, Subwayrat Ratzilla status, Meteorite embedded-Ratzilla status, Meteorite native-DOM status, evidence links, divergence reason, diagnostics coverage, and next action.

#### Scenario: Embedded support does not imply native DOM parity
r[renderer_parity_matrix.embedded_ratzilla_surface_rows.scenario]
- GIVEN a Subwayrat fixture renders inside Meteorite by mounting a Ratzilla terminal surface
- WHEN the renderer parity matrix describes that fixture or capability
- THEN the matrix records embedded-Ratzilla evidence separately from native Meteorite DOM evidence and keeps any missing Dioxus projection visible with an explicit next action.

#### Scenario: Invalid embedded parity row fails validation
r[renderer_parity_matrix.embedded_ratzilla_surface_rows.validation]
- GIVEN a parity row marks Meteorite native-DOM support complete using only embedded Ratzilla evidence, omits the embedded surface evidence, omits a divergence reason, or lacks a next action for native DOM parity
- WHEN matrix validation runs
- THEN validation fails with deterministic diagnostics naming the feature ID, renderer column, missing field, and invalid status relationship.
