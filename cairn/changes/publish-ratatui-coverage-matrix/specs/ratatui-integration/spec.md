# Ratatui Integration Specification Delta

## Purpose

Adds a deterministic Ratatui coverage inventory so the Rats workspace can decide which Ratatui APIs are pass-through dependencies, wrapped Subwayrat behavior, showcase-only evidence, renderer-owned shell behavior, unsupported surfaces, or future implementation gaps.

## Requirements

### Requirement: Ratatui coverage inventory
r[ratatui_integration.coverage_inventory] The system MUST publish a checked-in Ratatui coverage inventory that maps Ratatui API families to a stable feature ID, API family, current workspace owner, Subwayrat status, Meteorite or Ratcore relationship where applicable, evidence links, unsupported or divergent reason, and next action for incomplete work.

#### Scenario: Coverage inventory classifies Ratatui surfaces
r[ratatui_integration.coverage_inventory.scenario]
- GIVEN Ratatui API families for widgets, layout, style, text, symbols, buffers, backends, terminal lifecycle, macros, and feature flags
- WHEN the coverage inventory is rendered or validated
- THEN each row classifies the surface as pass-through, wrapped, showcase-only, renderer-owned, unsupported, or needs-evidence with deterministic evidence or a next action.

#### Scenario: Malformed coverage inventory fails safely
r[ratatui_integration.coverage_inventory.validation]
- GIVEN duplicate feature IDs, missing owner fields, unknown statuses, complete rows without evidence, unsupported rows without reasons, or incomplete rows without next actions
- WHEN the coverage inventory is validated
- THEN deterministic diagnostics are returned and malformed rows are not treated as implementation approval.
