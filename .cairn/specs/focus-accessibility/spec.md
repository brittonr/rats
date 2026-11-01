# Focus Accessibility Specification

## Purpose

Defines the `focus-accessibility` capability.

## Requirements

### Requirement: Shared focus graph
r[focus_accessibility.graph] The system MUST provide a renderer-neutral focus graph with focus scopes, focusable nodes, order edges, roles, labels, disabled flags, hidden flags, and active focus state.

#### Scenario: Nested focus scopes are explicit
r[focus_accessibility.graph.scenario]
- GIVEN an application has panels, menus, dialogs, lists, and form controls
- WHEN it registers focus nodes and scopes
- THEN the focus graph records traversal order, nesting, roles, labels, disabled state, hidden state, and the active node without renderer-specific attributes.

### Requirement: Deterministic focus traversal
r[focus_accessibility.traversal] The system MUST implement focus traversal, roving focus, modal focus traps, activation eligibility, and focus restoration as pure deterministic transforms.

#### Scenario: Modal trap keeps focus inside scope
r[focus_accessibility.traversal.scenario]
- GIVEN a modal scope is active with enabled and disabled focusable nodes
- WHEN traversal or activation is requested
- THEN focus remains inside the modal scope, skips disabled or hidden nodes, and reports deterministic diagnostics when no valid target exists.

### Requirement: Accessibility renderer adapters
r[focus_accessibility.adapters] The system SHALL expose renderer adapters that map shared focus and semantic metadata to Meteorite ARIA/live-region behavior and Subwayrat focus styling or status announcements.

#### Scenario: Shared semantics become platform output
r[focus_accessibility.adapters.scenario]
- GIVEN a focus transition emits role, label, shortcut, and status metadata
- WHEN Meteorite and Subwayrat adapters consume the transition
- THEN Meteorite receives appropriate accessible web metadata and Subwayrat receives deterministic focus/status information for terminal presentation.

### Requirement: Widget focus integration
r[focus_accessibility.integration] The system SHOULD integrate shared focus metadata into command palettes, leader-key overlays, chrome menus, dialogs, tables, trees, and forms.

#### Scenario: Composite widgets expose focus semantics
r[focus_accessibility.integration.scenario]
- GIVEN a composite widget manages internal navigation
- WHEN it integrates the shared focus model
- THEN the widget exposes active item, disabled items, labels, roles, shortcuts, and announcements through shared focus semantics.

### Requirement: Renderer-neutral semantic tree
r[accessibility_semantics.tree] The system MUST project accepted UI state into a renderer-neutral semantic tree with stable node identity, surface root, parent and order, role, name, description, value, state, relations, collection metadata, available actions, and live-announcement metadata for both focusable and non-focusable nodes.

#### Scenario: Composite semantics include descriptive content
r[accessibility_semantics.tree.scenario]
- GIVEN an accepted dialog/menu or tree projection contains labels, descriptions, disabled actions, selected or expanded items, and non-focusable descriptive nodes
- WHEN its semantic tree is built
- THEN the tree MUST preserve stable identity, hierarchy, order, roles, names, relationships, collection metadata, states, and eligible actions without DOM, terminal, or native accessibility objects.

### Requirement: Bounded semantic vocabulary
r[accessibility_semantics.vocabulary] The system MUST define and validate a bounded renderer-neutral role, state, property, relation, and action vocabulary with explicit renderer support, fallback, or unsupported metadata.

#### Scenario: Unsupported mapping remains visible
r[accessibility_semantics.vocabulary.scenario]
- GIVEN a semantic role, state, relation, or action is malformed, contradictory, unknown, or unsupported by a renderer target
- WHEN projection or adapter validation runs
- THEN it MUST return a deterministic diagnostic or explicit fallback and MUST NOT silently claim native, web, or terminal support.

### Requirement: Semantic tree validation
r[accessibility_semantics.validation] The system MUST reject duplicate node IDs, missing or multiple invalid roots, parent or relation cycles, missing references, malformed values, incompatible role/state/action combinations, and focus mappings to rejected semantic nodes atomically.

#### Scenario: Invalid semantic graph preserves accepted output
r[accessibility_semantics.validation.scenario]
- GIVEN a candidate semantic snapshot contains a duplicate, cycle, dangling relation, invalid range, incompatible action, or stale focus reference
- WHEN validation runs
- THEN the previous accepted semantic snapshot MUST remain unchanged and ordered deterministic diagnostics MUST identify the rejected records.

### Requirement: Generation-checked semantic updates
r[accessibility_semantics.incremental_updates] The system SHALL support complete semantic snapshots and atomic generation-checked add, replace, reorder, and remove updates whose accepted result is equivalent to rebuilding the same full snapshot.

#### Scenario: Stale semantic update fails closed
r[accessibility_semantics.incremental_updates.scenario]
- GIVEN an incremental update has a stale base generation, duplicate operation, dangling relation, invalid removal, or cyclic replacement
- WHEN it is applied
- THEN the update MUST be rejected without partially changing the accepted tree and MUST return deterministic diagnostics.

### Requirement: Semantic action routing
r[accessibility_semantics.action_routing] The system MUST normalize semantic action requests into typed application intents only after validating the observed generation, node identity, visibility, enablement, exposed action set, value input, and associated application target.

#### Scenario: Assistive action obeys shared enablement
r[accessibility_semantics.action_routing.scenario]
- GIVEN a semantic action targets a current enabled node or a stale, hidden, disabled, unsupported, or malformed node
- WHEN the action is routed
- THEN only the current eligible request MUST produce an application intent, while every rejected request preserves accepted state and returns a deterministic diagnostic.

### Requirement: Semantic renderer adapters
r[accessibility_semantics.adapters] The system SHALL provide checked Meteorite ARIA/live-region and Subwayrat focus/status semantic projections and SHALL keep renderer-measured bounds, platform focus operations, event objects, and native accessibility nodes in renderer-owned adapters.

#### Scenario: Renderer outputs preserve meaning without false equivalence
r[accessibility_semantics.adapters.scenario]
- GIVEN equivalent shared semantic nodes are consumed by Meteorite and Subwayrat
- WHEN each renderer builds its local accessibility output
- THEN stable identities, names, roles, states, relations, actions, and diagnostics MUST agree, while platform-specific fields, unsupported capabilities, and terminal limitations remain explicit.

### Requirement: Semantic fixture evidence
r[accessibility_semantics.fixture_evidence] The system SHOULD publish deterministic semantic fixture and replay evidence separately from visual snapshots and screen-reader or native-platform runtime evidence.

#### Scenario: Semantic evidence cannot masquerade as platform proof
r[accessibility_semantics.fixture_evidence.scenario]
- GIVEN a fixture has a valid semantic snapshot and hash but no browser or native accessibility runtime receipt
- WHEN evidence is classified
- THEN semantic projection MAY be complete while platform runtime evidence MUST remain untested, partial, or unsupported with a reason.

### Requirement: Accessibility source adoption record
r[accessibility_semantics.source_adoption] The system MUST record reviewed WAI-ARIA APG, React Aria/Stately, AccessKit, and Xilem/Masonry revisions or dated snapshots, licenses, adopted concepts, rejected framework coupling, and attribution obligations before implementation is represented as source adoption.

#### Scenario: Unpinned source cannot justify copied behavior
r[accessibility_semantics.source_adoption.scenario]
- GIVEN an implementation claims to copy or adapt source-specific behavior
- WHEN source evidence is reviewed
- THEN immutable source identity, license, copied regions if any, and applicable notices MUST be present or the implementation MUST be described only as an independently developed Rats contract.

### Requirement: Accessibility framework boundary
r[accessibility_semantics.boundary] Ratcore semantic tree construction, validation, updates, and action routing MUST remain pure in-memory logic without Dioxus, DOM, ARIA attribute, AccessKit, Iced, Xilem/Masonry, Ratatui, terminal, window, screen-reader, or platform accessibility dependencies.

#### Scenario: Semantic core runs without a renderer
r[accessibility_semantics.boundary.scenario]
- GIVEN semantic inputs, accepted state, and an action request
- WHEN the pure semantic APIs execute
- THEN all outputs and diagnostics MUST be deterministic without mounting a DOM, opening a terminal or window, or initializing a platform accessibility backend.

### Requirement: Semantic accessibility verification
r[accessibility_semantics.verification] The change MUST publish paired tree, update, action, adapter, fixture, framework-boundary, focused package, dependency-direction, and source-adoption evidence before the expanded semantic-tree contract is accepted.

#### Scenario: Verification keeps platform claims truthful
r[accessibility_semantics.verification.scenario]
- GIVEN semantic projection checks pass while a browser, terminal, native adapter, or screen-reader runtime remains unsupported or untested
- WHEN closeout evidence is reviewed
- THEN the semantic contract MAY be accepted, but missing platform/runtime evidence MUST remain visible and MUST NOT be inferred from pure projection tests.

### Requirement: Modal focus frame stack

r[focus_accessibility.modal_stack] The focus graph MUST store each active modal scope with the focus snapshot that existed before that modal entered.

#### Scenario: Scope and restoration leave together

r[focus_accessibility.modal_stack.scenario]
- GIVEN a base surface opens a lower modal and then an upper modal
- WHEN the stack is inspected
- THEN each modal scope MUST have one aligned restoration snapshot and the upper modal MUST be the active frame.

### Requirement: Atomic modal entry

r[focus_accessibility.modal_entry] Modal entry MUST validate scope existence, modal classification, duplicate policy, and eligible targets before changing focus or the stack.

#### Scenario: Invalid upper modal preserves the lower trap

r[focus_accessibility.modal_entry.scenario]
- GIVEN a lower modal is active and a new scope is missing, non-modal, duplicate below the top, or has no eligible target
- WHEN entry is requested
- THEN the complete lower frame, active focus, and accepted graph MUST remain unchanged with a typed diagnostic.

### Requirement: Top-modal focus boundary

r[focus_accessibility.modal_top_boundary] Traversal, direct focus, activation, semantic actions, and contextual focus checks MUST use only the top modal as the active trap.

#### Scenario: Lower and base controls cannot receive focus

r[focus_accessibility.modal_top_boundary.scenario]
- GIVEN two modal frames are active
- WHEN focus movement or activation targets the lower modal or base surface
- THEN the request MUST fail with a deterministic modal-escape result and MUST preserve the top-modal focus.

### Requirement: One-edge modal close and restoration

r[focus_accessibility.modal_restoration] Closing MUST remove only the top modal, restore its saved eligible focus, and reactivate the next lower modal trap when present.

#### Scenario: Closing the upper modal restores the lower modal

r[focus_accessibility.modal_restoration.scenario]
- GIVEN base focus, lower-modal focus, and upper-modal focus are stored in order
- WHEN the upper modal closes
- THEN lower-modal focus MUST become active and the lower scope MUST remain the active modal boundary.

### Requirement: Deterministic modal fallback

r[focus_accessibility.modal_fallback] If saved focus is missing, hidden, disabled, or outside the restored boundary, close MUST select the first eligible target in that boundary or reject without partial mutation.

#### Scenario: Stale saved focus cannot escape

r[focus_accessibility.modal_fallback.scenario]
- GIVEN the saved target disappears before close
- WHEN restoration runs
- THEN focus MUST remain inside the next active modal or valid base boundary and the transition MUST record the fallback.

### Requirement: Duplicate and unmatched modal operations

r[focus_accessibility.modal_lifecycle] Re-entering the current top modal MUST be idempotent, duplicate entry below the top MUST fail, and close on an empty stack MUST fail without focus mutation.

#### Scenario: Repeated open does not replace history

r[focus_accessibility.modal_lifecycle.scenario]
- GIVEN a modal is already the top frame
- WHEN the same scope enters again
- THEN the stack and saved focus MUST remain unchanged and later close MUST restore the original snapshot.

### Requirement: Modal compatibility and authority boundary

r[focus_accessibility.modal_boundary] `modal_scope()` MUST remain a top-frame compatibility view, and renderer focus operations, dialog payloads, authorization, and effects MUST remain outside Ratcore.

#### Scenario: Focus restoration does not authorize a dialog action

r[focus_accessibility.modal_boundary.scenario]
- GIVEN a modal transition restores focus and a dialog emits an action intent
- WHEN the application receives both values
- THEN the renderer MAY apply focus, but the application MUST perform current identity and authorization checks before an effect.

### Requirement: Nested modal source adoption and verification

r[focus_accessibility.modal_verification] The change MUST record source adoption and provide nested, duplicate, stale, empty, adapter, semantic, contextual-action, boundary, and focused-package evidence.

#### Scenario: One-modal tests do not prove nested restoration

r[focus_accessibility.modal_verification.scenario]
- GIVEN existing single-modal trap and restore tests pass
- WHEN completion is evaluated
- THEN the change MUST remain incomplete without two-level and three-level close-order evidence.

### Requirement: Tooltip contract

r[focus_accessibility.tooltip_contract] A tooltip SHALL expose `role="tooltip"` on its content and SHALL describe its trigger with `aria-describedby`. Escape SHALL dismiss it while focus stays on the trigger. A tooltip SHALL NOT be the only accessible name of a control: an icon-only trigger SHALL carry its own label or accessible name, and the tooltip SHALL add description only.

#### Scenario: Trigger keeps its name and references the tooltip

r[focus_accessibility.tooltip_contract.scenario]
- GIVEN an icon trigger with an accessible name and a tooltip
- WHEN the tooltip renders open
- THEN the trigger MUST publish `aria-describedby` for the tooltip content
- AND the trigger's own accessible name MUST remain present
- AND Escape MUST dismiss the tooltip without moving focus
- AND pointer movement onto tooltip content remains owned by the pinned primitive and is not claimed as a hover bridge
