## Context

`rat-chrome` has pure menu navigation and mutable context-menu and dialog models. Menu activation can return a label. Meteorite context-menu items can store executable closures.

Meteorite overlays and dialogs invoke close callbacks from DOM handlers. Leader menus have a separate Ratcore model and direct Dioxus mutation.

## Decisions

### 1. Inventory exact production slices

**Choice:** The inventory classifies menu catalogs, context menus, leader menus, dialogs, overlay lifecycle, action identity, focus, geometry, callbacks, and authority.

The first migration names each production adapter. Similar popovers and tooltips remain renderer-owned unless the inventory proves shared behavioral value.

**Rationale:** A shared name does not prove that two components have the same behavior.

### 2. Use stable menu and action identities

**Choice:** Menu descriptors use stable item identities and optional caller action identities. Separators and submenus have explicit kinds.

The shared catalog stores no closures, renderer nodes, or arbitrary payloads. The caller resolves payloads after it receives an activation proposal.

**Rationale:** Labels are display data. Closures hide authority and prevent deterministic replacement.

### 3. Validate menu catalogs atomically

**Choice:** Catalog validation checks duplicate identities, missing parents, cycles, excessive depth, excessive items, invalid order, and stale generations.

A failed replacement preserves the previous catalog, focus, and open path.

**Rationale:** Partial replacement can route activation to the wrong action.

### 4. Model menu transitions explicitly

**Choice:** Messages cover open, dismiss, focus, next, previous, first, last, enter submenu, leave submenu, activate, pointer focus, and catalog replacement.

Transitions report accepted, ignored, or rejected state. They also return typed activation, dismissal, and focus intents.

**Rationale:** Boolean methods and direct callbacks do not explain no-op or rejection behavior.

### 5. Keep dialogs as a separate family

**Choice:** Dialog state uses stable control identities, caller-controlled open state, focused control, generation, and dismissal policy.

Messages cover open synchronization, focus movement, direct focus, activate, accept, cancel, escape, backdrop dismissal, and replacement.

**Rationale:** A dialog is not a menu. The two families share transition conventions, not one state type.

### 6. Make overlay lifecycle explicit

**Choice:** Open and close transitions can request initial focus, focus movement, and focus return to a supplied trigger identity.

Renderers execute focus and own focus traps. Unsupported focus operations return adapter diagnostics.

**Rationale:** Focus behavior is semantic, but native focus handles belong to the renderer.

### 7. Keep geometry and effects local

**Choice:** Ratcore projections contain named parts, state, relationships, actions, and semantic facts. They contain no coordinates or renderer nodes.

Activation and dismissal remain proposals. The application validates current identity, capability, and authorization before effects.

**Rationale:** Reusable interaction logic cannot authorize application commands.

### 8. Migrate in bounded slices

**Choice:** Implement menu catalog and context-menu adapters first. Then adapt leader menus and dialogs with separate focused evidence.

Compatibility wrappers can preserve constructors where they do not preserve callback-bearing shared state or label identity.

**Rationale:** Independent slices limit behavior changes and make failures easier to locate.

## Validation Strategy

- Test catalog validation, traversal, hierarchy, disabled items, replacement, and bounded depth.
- Test dialog focus, activation, cancellation, dismissal policy, stale replacement, and empty controls.
- Compare typed transitions and semantic projections across named terminal and browser adapters.
- Prove that geometry, native focus, callbacks, payloads, executors, and authority stay outside Ratcore.
- Run focused formatting, tests, lint, dependency checks, browser evidence, and Cairn gates.

## Risks

- Existing callback-bearing menu APIs can require a staged deprecation.
- Browser focus traps have native behavior that a pure reducer cannot execute.
- Menu and dialog scope can grow. The inventory and staged gates must keep each adapter explicit.
