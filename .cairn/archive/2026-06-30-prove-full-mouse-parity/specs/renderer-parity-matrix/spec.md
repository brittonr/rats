# Renderer Parity Matrix Specification Delta

## Purpose

Extends renderer parity evidence with a full mouse support capability matrix.

## Requirements

### Requirement: Full mouse support matrix
r[renderer_parity_matrix.full_mouse_support_matrix] The system SHALL publish a validated full mouse support matrix with stable capability IDs, event class, surface family, shared core owner, Subwayrat terminal status, Subwayrat Ratzilla status, Meteorite DOM status, evidence links, unsupported or divergent reasons, diagnostics coverage, and next action.

#### Scenario: Mouse support row has actionable status
r[renderer_parity_matrix.full_mouse_support_matrix.scenario]
- GIVEN a mouse capability is complete, partial, unsupported, blocked, or intentionally divergent for one or more renderers
- WHEN the full mouse support matrix is authored
- THEN exactly one stable row records renderer statuses, shared-core owner, evidence, unsupported or divergent reason, diagnostic coverage, and next action.

#### Scenario: Complete status requires proof
r[renderer_parity_matrix.full_mouse_support_matrix.validation]
- GIVEN a matrix row marks a renderer or surface capability as complete
- WHEN matrix validation runs
- THEN the row must cite passing replay, adapter, smoke, or deterministic test evidence, or validation fails with a diagnostic naming the missing evidence field.
