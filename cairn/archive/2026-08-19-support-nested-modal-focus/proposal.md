## Why

`FocusGraph` stores one active `modal_scope` and a separate stack of focus targets. A second modal overwrites the active scope. Closing that modal clears the scope instead of restoring the lower modal trap.

The current contract proves one modal only. It does not define nested entry, duplicate entry, lower-layer restoration, or failed-close behavior.

A modal stack can bind each active scope to its saved focus state. The top frame can remain the only traversal and activation boundary.

## What Changes

- Inventory focus graph, dialog, overlay, semantic, contextual-action, and renderer assumptions about one active modal.
- Replace the split modal scope and restore data with validated modal frames.
- Define nested entry, top-modal traversal, duplicate entry, close order, focus restoration, fallback, and rejection behavior.
- Preserve `modal_scope()` as a compatibility view of the top modal.
- Add typed diagnostics for invalid modal scope, duplicate nesting, empty modal, and close-without-open operations.
- Add deterministic tests for two-level and three-level modal sequences.
- Record the pinned `ratcn` modal reference and the independent Rats implementation boundary.

## Out of Scope

- DOM portals, terminal geometry, backdrop rendering, animation, browser focus APIs, or native accessibility focus.
- A universal overlay runtime or component tree.
- Automatic authorization of dialog actions or downstream effects.
- Silent focus repair outside the documented modal fallback policy.

## Impact

- **Files**: Ratcore focus model, validation, traversal, tests, semantic fixtures, adapters, and focus documentation.
- **Compatibility**: `modal_scope()` continues to return the top scope. New stack access uses typed read-only projections.
- **Behavior**: nested close restores the lower modal trap before it restores base focus.
- **Testing**: nested entry and close, duplicate scope, missing scope, empty modal, stale focus, modal escape, and adapter projections.
