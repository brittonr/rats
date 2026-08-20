## Context

`FocusGraph` stores `modal_scope: Option<FocusScopeId>` and `restore_stack: Vec<FocusNodeId>`. These values do not describe the same stack frame.

A nested modal overwrites `modal_scope`. Closing the top modal clears the trap before base focus is restored.

## Reference Source

The design review used `kristoferlund/ratcn` commit `ff399f23dda05751c4774d1d13a8421473db0fdc`. The reviewed file was `runtime/modal.rs`.

Ratcn uses the MIT license. Rats will use independent types, diagnostics, and transition rules. No source region is approved for copying.

## Decisions

### 1. Store modal frames

**Choice:** Replace the split fields with an ordered stack of modal frames.

Each frame contains a typed modal scope and the exact focus snapshot observed before entry. The top frame is the active trap.

**Rationale:** Scope and restoration data must enter and leave together.

### 2. Keep the compatibility view

**Choice:** `modal_scope()` returns the scope from the top frame. A new read-only projection exposes the complete scope order.

**Rationale:** Existing one-modal callers keep their current query.

### 3. Validate entry before mutation

**Choice:** The target scope must exist, be marked modal, and contain an eligible focus target.

An invalid candidate preserves the full graph and modal stack. It returns a typed `FocusError`.

**Rationale:** Partial entry can leave focus outside the active trap.

### 4. Define duplicate entry

**Choice:** Entry of the current top scope is idempotent. It does not replace the saved focus snapshot.

Entry of a scope that exists below the top is rejected. The error identifies that scope.

**Rationale:** Duplicate lower frames create two possible restoration histories.

### 5. Restore one stack edge at a time

**Choice:** Closing removes only the top frame. The next lower frame becomes the active trap.

The reducer restores the saved focus if that target remains eligible inside the new active boundary.

If the target is not eligible, the reducer selects the first eligible target in that boundary. The transition records the fallback.

**Rationale:** A removed or disabled target cannot become accepted active focus.

### 6. Reject unmatched close

**Choice:** Closing an empty modal stack returns a typed diagnostic and preserves focus.

**Rationale:** An unmatched close is an invalid lifecycle operation.

### 7. Keep effects and platform focus outside Ratcore

**Choice:** The stack returns focus transitions and semantic facts only.

Renderer adapters execute DOM, terminal, or native focus operations. Applications validate dialog actions before effects.

**Rationale:** Focus eligibility does not grant application authority.

## Validation Strategy

- Add the failing lower-modal restoration test first.
- Test two-level and three-level entry and close sequences.
- Test duplicate top, duplicate lower, missing scope, non-modal scope, and empty modal scope.
- Test removed and disabled restoration targets.
- Test traversal, direct focus, semantic actions, and contextual actions against the top scope.
- Run Ratcore, adapter, boundary, downstream-authority, and Cairn checks.

## Risks

- Existing callers can rely on undocumented repeated entry behavior. Compatibility tests must identify these callers.
- A focus fallback can change an announcement. Adapter fixtures must record the accepted transition.
- Renderer overlay stacks can differ from the focus stack. Integration checks must reject a mismatched top modal.
