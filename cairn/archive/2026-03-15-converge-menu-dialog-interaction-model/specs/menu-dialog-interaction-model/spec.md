# Menu and Dialog Interaction Model Specification Delta

## Purpose

Defines pure menu and dialog interaction families with bounded Subwayrat and Meteorite adapters.

## ADDED Requirements

### Requirement: Menu and dialog ownership inventory

r[menu_dialog_model.inventory] The system MUST inventory maintained menus, context menus, leader menus, dialogs, overlay lifecycle, catalogs, identities, focus, callbacks, geometry, semantics, and application authority before migration.

#### Scenario: Similar overlays do not enter the pilot implicitly

r[menu_dialog_model.inventory.scenario]
- GIVEN menus, dialogs, palettes, popovers, tooltips, and mobile navigation can use overlays
- WHEN the inventory selects production adapters
- THEN it MUST name each included path, owner, migration action, and evidence plan and MUST classify every excluded family.

### Requirement: Explicit menu and dialog policy

r[menu_dialog_model.policy] The system MUST document traversal, hierarchy, disabled state, activation, dismissal, focus request, focus return, replacement, bounds, and compatibility policy before adapters migrate.

#### Scenario: Renderer differences remain visible

r[menu_dialog_model.policy.scenario]
- GIVEN terminal and browser adapters differ in event order, focus, dismissal, or callback behavior
- WHEN shared policy selects or configures behavior
- THEN evidence MUST name each compatibility, user-visible, accessibility, and unsupported-operation result.

### Requirement: Stable menu interaction model

r[menu_dialog_model.menu_model] The menu model MUST use stable item and action identities, explicit item kinds, validated hierarchy, atomic generation, eligible focus, bounded open path, and explicit policy without callbacks or label-based identity.

#### Scenario: Invalid menu replacement preserves accepted state

r[menu_dialog_model.menu_model.scenario]
- GIVEN a catalog has duplicate identities, missing parents, a cycle, excessive depth, excessive items, invalid order, or a stale generation
- WHEN replacement validation runs
- THEN it MUST reject the catalog, preserve accepted focus and open path, and return deterministic diagnostics without partial repair.

### Requirement: Pure menu reducer

r[menu_dialog_model.menu_reducer] The menu reducer MUST process open, dismiss, traversal, direct focus, submenu entry, submenu exit, pointer focus, activation, and replacement through typed accepted or preserved transitions.

#### Scenario: Menu activation returns identity

r[menu_dialog_model.menu_reducer.scenario]
- GIVEN an eligible focused action in the current generation
- WHEN activation occurs
- THEN the reducer MUST return a typed action proposal and ordered dismissal and focus intents without executing a closure or returning a label as identity.

### Requirement: Menu projection and semantics

r[menu_dialog_model.menu_projection] The menu projection MUST derive named menu, item, separator, submenu, focus, eligibility, action, relationship, position, set-size, and semantic facts from accepted state.

#### Scenario: Adapters do not traverse independently

r[menu_dialog_model.menu_projection.scenario]
- GIVEN an accepted nested menu
- WHEN visual and accessibility adapters build output
- THEN both MUST consume the same current level, item order, focused identity, eligibility, hierarchy, and actions.

### Requirement: Stable dialog interaction model

r[menu_dialog_model.dialog_model] The dialog model MUST use caller-controlled open state, stable control identities, eligible focus, optional trigger identity, atomic generation, and explicit dismissal policy.

#### Scenario: Invalid dialog replacement fails closed

r[menu_dialog_model.dialog_model.scenario]
- GIVEN controls are duplicate, missing, disabled without fallback, excessive, contradictory, or stale
- WHEN dialog facts are replaced
- THEN invalid input MUST preserve accepted state and return diagnostics without opening, closing, or focusing an unrelated control.

### Requirement: Pure dialog reducer

r[menu_dialog_model.dialog_reducer] The dialog reducer MUST process open synchronization, focus movement, direct focus, activate, accept, cancel, escape, backdrop dismissal, close, and replacement through typed transitions.

#### Scenario: Dismissal reason and focus return are ordered

r[menu_dialog_model.dialog_reducer.scenario]
- GIVEN an open dialog has a valid trigger and dismissal policy
- WHEN accept, cancel, escape, backdrop, or close-button input occurs
- THEN the transition MUST identify the reason, request caller-controlled close, and request focus return in documented order without executing focus.

### Requirement: Dialog projection and semantics

r[menu_dialog_model.dialog_projection] The dialog projection MUST derive dialog, title, body-slot, control, action, modal, active, disabled, relationship, focus, and semantic facts without renderer nodes or geometry.

#### Scenario: Modal semantics use accepted state

r[menu_dialog_model.dialog_projection.scenario]
- GIVEN an accepted open or closed dialog model
- WHEN renderer and semantic projections are built
- THEN open state, controls, focus, relationships, and actions MUST agree without renderer-local behavior policy.

### Requirement: Menu and dialog renderer adapters

r[menu_dialog_model.adapters] Named Subwayrat and Meteorite adapters MUST normalize physical input into shared messages and translate projections and intents into renderer-owned geometry, focus, drawing, markup, callbacks, and content slots.

#### Scenario: Adapters share behavior, not mechanics

r[menu_dialog_model.adapters.scenario]
- GIVEN equivalent accepted state and semantic input
- WHEN terminal and browser adapters process a sequence
- THEN transitions, intents, projections, and diagnostics MUST agree while geometry, event lifetime, focus APIs, and presentation remain local.

### Requirement: Menu and dialog compatibility boundary

r[menu_dialog_model.compatibility] The migration MUST provide typed replacements for callback-bearing shared menu data and label-based action identity while preserving safe public wrappers where possible.

#### Scenario: Current payload resolves after intent

r[menu_dialog_model.compatibility.scenario]
- GIVEN activation returns a stable action identity
- WHEN a compatibility adapter handles the intent
- THEN it MUST resolve the current caller payload and authority before callback or effect execution and MUST reject missing or stale identities.

### Requirement: Menu and dialog framework boundary

r[menu_dialog_model.boundary] Shared logic MUST remain pure and MUST NOT own geometry, renderer nodes, native focus, callbacks, action payloads, clocks, executors, I/O, persistence, or application authorization.

#### Scenario: Typed activation does not grant authority

r[menu_dialog_model.boundary.scenario]
- GIVEN a menu item or dialog control produces an activation proposal
- WHEN the application receives the proposal
- THEN the application MUST attach current identity and authorization, and the reducer MUST NOT execute or authorize the command.

### Requirement: Menu and dialog verification

r[menu_dialog_model.verification] The migration MUST publish inventory, policy, model, reducer, projection, semantics, adapter, compatibility, boundary, mounted, lint, and dependency evidence for each staged family.

#### Scenario: One family cannot close the other

r[menu_dialog_model.verification.scenario]
- GIVEN menu evidence passes but dialog evidence is missing, or dialog evidence passes but menu evidence is missing
- WHEN closeout is evaluated
- THEN only the evidenced family can complete, and the other family MUST remain incomplete with a named next action.
