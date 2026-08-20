## Context

`OutlineState` wraps `rat-editor::Editor`, heading facts, parser configuration, TODO keywords, scroll offset, and a dirty flag. Actions call `ensure_index`, and rendering also calls it.

Rendering adjusts scroll to keep the cursor visible. `rebuild_index` uses a raw trait-object pointer because the parser can live inside the same mutable state.

## Decisions

### 1. Keep the model local

**Choice:** The interaction model remains in `rat-outline`. It does not add a Ratcore document, view, text-position, decoration, or history API.

**Rationale:** The accepted document/view evaluation requires more consumers and separate implementation Cairns before shared promotion.

### 2. Separate semantic and renderer owners

**Choice:** The outline model owns content revision, editor content, cursor, heading index, folds, TODO policy, and accepted interaction state.

Renderer state owns terminal area, visible-row count, scroll offset, styles, gutter width, and hit maps. The application owns file and persistence effects.

**Rationale:** Rendering must not repair content or heading meaning.

### 3. Make index consistency an update invariant

**Choice:** Each accepted content or parser change produces a new content revision and a matching heading index before update returns.

The model does not expose a dirty accepted state. A failed rebuild preserves the previous accepted model and returns diagnostics.

**Rationale:** Consumers must not depend on a later render or query to make state valid.

### 4. Remove self-owned parser borrowing

**Choice:** Built-in parser strategy uses an explicit enum. A custom parser remains caller-owned and enters update as a supplied parser capability.

The model stores parser identity and revision facts, not a boxed callback. Update uses ordinary scoped borrows and no raw pointer.

**Rationale:** Callback ownership inside mutable state caused the unsafe borrow workaround and prevents deterministic equality.

### 5. Use typed messages and transitions

**Choice:** Messages cover text editing, cursor movement, visibility cycling, TODO cycling, promotion, demotion, fold all, unfold all, subtree movement, parser replacement, content replacement, and viewport facts.

Transitions classify accepted, ignored, or rejected behavior. They return diagnostics, logical invalidation, and caller intents where application action is required.

**Rationale:** Typed transitions make no-op and invalid structure visible to tests and callers.

### 6. Keep subtree edits atomic

**Choice:** Promotion, demotion, movement, and heading insertion compute a complete candidate document and index before commit.

Invalid level changes, stale revisions, malformed parser output, overflow, and unsupported edits preserve the prior model.

**Rationale:** Partial text and index changes can make heading identity and folds disagree.

### 7. Make viewport updates explicit

**Choice:** The renderer supplies visible-row facts through a typed message before projection. Update computes a bounded scroll request or view state.

Rendering consumes an immutable projection and cannot change scroll, cursor, folds, index, or content.

**Rationale:** Cursor visibility policy is testable without giving rendering mutation authority.

### 8. Preserve compatibility without preserving the fault

**Choice:** A compatibility shell can expose current construction and action methods while delegating semantic updates to the new model.

A `StatefulWidget` adapter can maintain renderer state, but its render method cannot rebuild indexes or change semantic state.

**Rationale:** Existing callers need a migration path, not indefinite render-time mutation.

## Validation Strategy

- Test content revision and index agreement after every accepted edit.
- Test folds, TODO cycling, promotion, demotion, subtree movement, replacement, stale input, and rejection.
- Test built-in and custom parser boundaries without unsafe code.
- Render the same model repeatedly and prove semantic and view state remain unchanged.
- Run focused formatting, tests, lint, showcase checks, dependency checks, unsafe scans, and Cairn gates.

## Risks

- Public state fields can make compatibility extraction difficult.
- Parser output can contain unstable heading identity. The policy must define repair by accepted heading facts.
- Moving scroll updates out of rendering can change the timing of one frame. Compatibility evidence must record the result.
