# Component Inspection Evaluation Specification Delta

## Purpose

Keeps Iced evidence separate from the Subwayrat and Meteorite gate now that Iced is maintained.

## MODIFIED Requirements

### Requirement: Multi-family and maintained-renderer gate

r[component_inspection.family_matrix] Promotion MUST require at least two component families with meaningful common validation/presentation needs and maintained Subwayrat and Meteorite feasibility evidence; Iced evidence MUST remain separate and cannot satisfy the gate.

#### Scenario: One inspected component cannot justify a generic contract

r[component_inspection.family_matrix.scenario]
- GIVEN tabs can expose a title, generation, and diagnostics but another family has no matching need
- WHEN promotion is considered
- THEN the evaluation MUST localize or defer, MUST NOT treat two renderers of one shallow fixture as proof of a reusable inspection vocabulary, and MUST preserve reasoned renderer gaps.
