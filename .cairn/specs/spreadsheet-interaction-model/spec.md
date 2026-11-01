# Spreadsheet Interaction Model Specification

## Purpose

Defines the `spreadsheet-interaction-model` capability.

## Requirements

### Requirement: Spreadsheet interaction ownership inventory

r[spreadsheet_interaction.inventory] The system MUST inventory grid data, formulas, validators, function callbacks, cursor, selection, editing, history, clipboard, scrolling, widths, frozen extents, styles, geometry, and application authority before extraction.

#### Scenario: Every mixed field receives one owner

r[spreadsheet_interaction.inventory.scenario]
- GIVEN `SpreadsheetState` combines domain, interaction, renderer, and callback fields
- WHEN the inventory classifies the state and action dispatcher
- THEN every field and branch MUST have one canonical owner, migration action, compatibility impact, and evidence plan.

### Requirement: Explicit spreadsheet interaction policy

r[spreadsheet_interaction.policy] The system MUST document transition classification, domain revision, proposals, validation, clipboard, undo, cancellation, repair, invalidation, and compatibility policy before migration.

#### Scenario: Boolean behavior is not selected implicitly

r[spreadsheet_interaction.policy.scenario]
- GIVEN current actions return one boolean for changed, unchanged, invalid, and failed paths
- WHEN typed policy is selected
- THEN tests and evidence MUST name accepted, ignored, rejected, proposal, callback-order, API, and user-visible changes.

### Requirement: Revision-bound spreadsheet interaction model

r[spreadsheet_interaction.model] The pure model MUST bind a domain revision to typed cursor, selection, edit target, bounded draft, pending proposal identity, and explicit interaction policy without renderer objects or callbacks.

#### Scenario: Stale domain facts preserve state

r[spreadsheet_interaction.model.scenario]
- GIVEN a message or result refers to a stale revision, invalid range, missing cell, or mismatched proposal
- WHEN validation runs
- THEN it MUST preserve accepted interaction and domain state and return a deterministic diagnostic without guessing another target.

### Requirement: Pure spreadsheet interaction reducer

r[spreadsheet_interaction.reducer] The reducer MUST process typed navigation, selection, edit, formula-bar, clipboard, delete, paste, undo, cancellation, and result messages through accepted, ignored, or rejected transitions.

#### Scenario: Domain-changing edit returns a proposal

r[spreadsheet_interaction.reducer.scenario]
- GIVEN a complete edit targets the current domain revision
- WHEN commit occurs
- THEN the reducer MUST return a typed cell-mutation proposal and MUST NOT change grid, dependencies, validators, history, or external clipboard state.

### Requirement: Immutable spreadsheet interaction projection

r[spreadsheet_interaction.projection] A pure projection MUST derive cursor, selection, edit mode, draft, pending proposal, eligible actions, formula-bar facts, diagnostics, and logical invalidation from accepted domain and interaction state.

#### Scenario: Projection does not require a frame

r[spreadsheet_interaction.projection.scenario]
- GIVEN accepted domain and interaction state
- WHEN projection executes
- THEN it MUST return deterministic facts without a Ratatui frame, terminal size, physical hit map, style callback, or state mutation.

### Requirement: Spreadsheet domain authority

r[spreadsheet_interaction.domain_authority] Cell commit, delete, paste, undo, validation, formula, and dependency changes MUST remain atomic domain operations that consume typed proposals and return revision-bound typed results.

#### Scenario: Rejected proposal causes no partial mutation

r[spreadsheet_interaction.domain_authority.scenario]
- GIVEN validation, formula parsing, bounds, revision, or application policy rejects a proposal
- WHEN the domain owner resolves it
- THEN grid values, dependencies, history, and interaction state MUST remain unchanged and a typed result MUST return to the reducer.

### Requirement: Separate spreadsheet renderer state

r[spreadsheet_interaction.renderer_state] Ratatui geometry, hit maps, visible measurements, style callbacks, text measurement, and renderer scrolling MUST remain separate from semantic domain and interaction state.

#### Scenario: Rendering cannot update semantic state

r[spreadsheet_interaction.renderer_state.scenario]
- GIVEN accepted spreadsheet domain and interaction state enter rendering
- WHEN render, resize, or hit-map projection executes
- THEN it MUST NOT change grid, cursor, selection, edit draft, history, domain revision, or pending proposals.

### Requirement: Spreadsheet clipboard boundary

r[spreadsheet_interaction.clipboard_boundary] Copy and paste interaction MUST use bounded typed clipboard requests and supplied results while system clipboard acquisition, permission, and mechanism support remain application-owned.

#### Scenario: Clipboard failure preserves spreadsheet state

r[spreadsheet_interaction.clipboard_boundary.scenario]
- GIVEN clipboard permission fails, content is malformed or oversized, or a result is stale
- WHEN the result returns
- THEN the reducer and domain owner MUST reject it deterministically and preserve accepted spreadsheet state without partial paste.

### Requirement: Spreadsheet interaction compatibility

r[spreadsheet_interaction.compatibility] The migration MUST provide a documented path from combined `SpreadsheetState` and boolean `handle_action` calls to separate domain, interaction, renderer, and typed transition owners.

#### Scenario: Compatibility does not preserve mixed ownership

r[spreadsheet_interaction.compatibility.scenario]
- GIVEN an existing caller uses current action and rendering APIs
- WHEN it migrates through the compatibility shell
- THEN accepted behavior MUST use the reducer and domain proposal path, and callbacks or rendering MUST NOT become interaction authority.

### Requirement: Bounded spreadsheet promotion

r[spreadsheet_interaction.promotion] The first pure spreadsheet interaction model MUST remain in `rat-spreadsheet` until another maintained consumer and a follow-up Cairn justify Ratcore promotion.

#### Scenario: Local purity is not renderer parity

r[spreadsheet_interaction.promotion.scenario]
- GIVEN local reducer and replay tests pass
- WHEN shared status is evaluated
- THEN the system MUST NOT claim a Ratcore headless spreadsheet family or Meteorite parity without a second production adapter.

### Requirement: Spreadsheet interaction boundary

r[spreadsheet_interaction.boundary] The pure interaction module MUST have no Ratatui, physical geometry, callback, system clipboard, executor, I/O, persistence, or application authorization dependency.

#### Scenario: Proposal cannot bypass domain authority

r[spreadsheet_interaction.boundary.scenario]
- GIVEN interaction returns a cell, clipboard, or history proposal
- WHEN the caller receives it
- THEN current domain validation and application authority MUST run before mutation or effect execution.

### Requirement: Spreadsheet interaction verification

r[spreadsheet_interaction.verification] The extraction MUST publish inventory, policy, model, reducer, projection, domain, renderer, clipboard, compatibility, promotion, address-type, lint, and dependency evidence.

#### Scenario: Action coverage does not prove separation

r[spreadsheet_interaction.verification.scenario]
- GIVEN all current actions have reducer messages
- WHEN completion is evaluated
- THEN the change MUST remain incomplete if rendering can mutate semantic state or domain-changing proposals bypass current validation.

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
