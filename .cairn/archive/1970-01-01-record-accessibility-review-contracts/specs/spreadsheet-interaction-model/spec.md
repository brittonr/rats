# Spreadsheet Interaction Model Specification Delta

## ADDED Requirements

### Requirement: Semantic grid projection

r[spreadsheet_interaction.grid_semantics] Accepted spreadsheet state SHALL project one `SemanticRole::Grid` root and one `SemanticRole::GridCell` child per visible cell. The caller SHALL supply viewport row and column counts; the projection SHALL clamp them to the grid and to a fixed cell bound. The cursor cell SHALL be the only selected cell, an empty cell SHALL use its A1 address as its accessible name, and each cell SHALL carry its collection position. The projection SHALL NOT read geometry, clocks, focus handles, or renderer state.

#### Scenario: Bounded grid roles follow the cursor

r[spreadsheet_interaction.grid_semantics.scenario]
- GIVEN accepted spreadsheet state with a cursor and text in one cell
- WHEN the semantic projection is requested with a viewport
- THEN the root MUST be a Grid and every projected child MUST be a GridCell
- AND only the cursor cell MUST report selected
- AND the projected node count MUST stay within the fixed cell bound
- AND the snapshot MUST pass shared semantic validation
- AND the existing arrow/Enter editing key map MUST remain unchanged with no third map
