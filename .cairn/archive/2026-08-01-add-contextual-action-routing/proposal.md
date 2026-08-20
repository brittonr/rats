## Why

The shared action registry gives commands stable identity, metadata, shortcuts, enablement, and projections, but invocation still lacks one renderer-neutral answer to “which owner handles this action now?” An IDE-style shell can contain a focused editor, active pane, nested modal, menu, tree, and application fallback. The same action may be enabled for one context, shadowed by a modal, or handled by the nearest focused owner. If menus, keybindings, command palettes, pointer routes, and renderer callbacks resolve that independently, visible enablement and actual dispatch can diverge.

Qt's action/shortcut and model-view command patterns and GPUI/Zed's actions, focus handles, and key contexts provide useful references. Rats should adapt contextual action registration, focus-chain resolution, bubbling, and stable diagnostics into pure data while keeping callbacks, framework contexts, and execution in application shells.

## What Changes

- Audit pinned Qt and GPUI/Zed source/documentation revisions, licenses, action/context/focus behavior, and attribution obligations before source-specific implementation claims.
- Define renderer-neutral action contexts with stable IDs, parent relationships, lifecycle generation, semantic context facts, modal boundaries, and optional focus-node association.
- Define pure action-handler registrations containing action identity, owner context, applicability predicate, priority, propagation policy, and enablement/disabled reason metadata without executable callbacks.
- Resolve an action request against the current accepted context/focus chain into one deterministic target route or a typed disabled, blocked, stale, ambiguous, unsupported, or unhandled diagnostic.
- Make keybindings, menus, command palettes, toolbars, semantic actions, and pointer activation consume the same route/enablement projection rather than recomputing context policy.
- Execute accepted routes through the typed application-runtime shell after pure resolution; handler functions, tasks, windows, focus handles, and renderer events remain shell-owned.
- Pilot contextual routing in the workspace shell with application, workspace, pane, focused editor/tree, and modal contexts, including conflicting registrations and stale context generations.
- Add replay and projection evidence proving that visible action enablement and invoked route agree across Subwayrat, Meteorite, and the bounded Iced pilot where applicable.

## Out of Scope

- Storing Rust callbacks, closures, Dioxus event handlers, Iced messages/tasks, GPUI entities, Qt objects/signals, terminal handles, or windows in Ratcore.
- Replacing the action registry, focus graph, typed application runtime, or renderer event loops.
- Creating an unrestricted string expression language, global mutable service locator, dependency-injection framework, or plugin execution runtime.
- Automatically bubbling destructive or security-sensitive actions; propagation is explicit and may be prohibited by policy.
- Defining application authorization. Contextual UI enablement does not replace permission checks at effect boundaries.

## Impact

- **Files**: Ratcore action registry/context routing modules, workspace-shell action projections, menu/keymap/command-palette adapters, replay fixtures, action/invariant/parity documentation, and action-registry specification deltas.
- **Dependencies**: no Qt, GPUI, Zed, Dioxus, Iced, Ratatui, windowing, or executor dependency enters Ratcore.
- **Coordination**: this change depends on semantic IDs, typed application-runtime ownership, and the expanded semantic/focus model. The Dioxus command binding may dispatch accepted routes but must not become an alternate resolver.
- **Testing**: context graph validation, predicate and precedence tests, modal/propagation behavior, stale and ambiguous registrations, projection/dispatch agreement, replay parity, dependency-direction checks, focused package checks, and Cairn gates.
