## Context

`SpreadsheetState` stores domain data, interaction state, renderer configuration, and callback objects. Its event dispatcher mutates all of these owners and returns a boolean.

The package already uses typed coordinates. It also has formula-bar and header chrome. This change preserves those contracts and changes transition ownership.

## Decisions

### 1. Classify four owners

**Choice:** The inventory classifies spreadsheet domain state, interaction state, renderer state, and caller authority separately.

Domain state owns grid values, formula dependencies, accepted mutation history, and function behavior. Interaction state owns cursor, selection, edit drafts, and pending proposal identity.

Renderer state owns geometry, scroll measurements, visible extents, style callbacks, and hit maps. The caller owns external clipboard access and authorization.

**Rationale:** One combined state lets renderer or callback concerns enter semantic transitions.

### 2. Keep the reducer local

**Choice:** The first reducer remains in `rat-spreadsheet`. Ratcore promotion requires another maintained consumer and a separate Cairn.

**Rationale:** Local purity has immediate value, but one terminal implementation does not prove a shared spreadsheet family.

### 3. Bind interaction to a domain revision

**Choice:** Interaction state stores the accepted domain revision and typed cursor, selection, edit target, draft, and pending proposal identities.

Messages and proposal results include the expected revision. Stale results preserve interaction and domain state.

**Rationale:** Delayed validation or clipboard results must not change a different cell version.

### 4. Return typed transitions

**Choice:** Update returns accepted, ignored, or rejected status, typed intents, diagnostics, and logical invalidation.

No-op input returns ignored. Invalid coordinates, stale revisions, invalid edit phases, and mismatched results return rejected transitions.

**Rationale:** A boolean cannot explain why state changed or remained unchanged.

### 5. Separate proposals from domain mutation

**Choice:** Navigation and draft editing can update interaction state directly. Cell commit, delete, paste, undo, and formula changes return typed domain proposals.

The domain owner validates and applies a proposal atomically. It returns a typed result message with a new or preserved revision.

**Rationale:** Validation callbacks, formula evaluation, and application policy belong outside interaction routing.

### 6. Keep clipboard effects declarative

**Choice:** Copy returns a bounded clipboard-write request. Paste requests clipboard content or consumes explicitly supplied local content.

The pure reducer does not read the system clipboard. Compatibility adapters can use the existing in-memory clipboard.

**Rationale:** Clipboard acquisition and permission belong to the application shell.

### 7. Project immutable interaction facts

**Choice:** Projection derives cursor, selection, edit mode, draft, pending proposal, eligible actions, formula-bar facts, and invalidation from accepted state.

Renderer adapters add geometry and scrolling. Rendering cannot mutate domain or interaction state.

**Rationale:** Replay and drawing must observe the same accepted interaction state.

### 8. Preserve typed coordinates

**Choice:** All cross-module messages, proposals, results, and projections use `CellAddr`, `CellRange`, `RowIndex`, `ColumnIndex`, and typed counts.

Raw integers remain only at classified storage, iteration, compatibility, or renderer boundaries.

**Rationale:** The extraction must not undo the spreadsheet address migration.

### 9. Provide bounded compatibility

**Choice:** A compatibility shell can apply proposals immediately through current pure domain operations and map typed transition state to the old boolean result.

New code uses typed transitions. Compatibility cannot preserve render-time semantic mutation or callback authority inside the reducer.

**Rationale:** Existing callers need migration time without retaining the mixed ownership fault.

## Validation Strategy

- Test accepted, ignored, and rejected navigation and edit transitions.
- Test revision-bound commit, delete, paste, undo, validation, formula, and stale-result paths.
- Prove that rendering does not change domain or interaction state.
- Check typed coordinates and classify every remaining raw coordinate and callback boundary.
- Run focused formatting, tests, lint, showcase checks, dependency checks, and Cairn gates.

## Risks

- The current state is public and has many fields. Compatibility can require a staged deprecation.
- Formula and validator callbacks can hide nondeterminism. The inventory must keep them outside interaction state.
- A full undo redesign can expand scope. This change supports current bounded undo only.
