# Action Registry Specification

## Purpose

Defines the `action-registry` capability.

## Requirements

### Requirement: Shared action descriptors
r[action_registry.descriptors] The system MUST define renderer-neutral action descriptors with stable IDs, labels, optional descriptions, optional shortcuts, optional icons, categories, source metadata, and deterministic enablement state.

#### Scenario: Registry snapshot preserves action metadata
r[action_registry.descriptors.scenario]
- GIVEN a set of valid action descriptors from multiple contributors
- WHEN the action registry builds a snapshot
- THEN the snapshot preserves each descriptor's stable ID, display metadata, source metadata, category, shortcut, and enablement state without renderer-specific fields.

### Requirement: Renderer projection adapters
r[action_registry.projections] The system SHALL expose deterministic projections from action registry snapshots into keymap bindings, leader-key entries, command palette items, menu items, toolbar items, and shortcuts overlay sections.

#### Scenario: One registry feeds multiple command surfaces
r[action_registry.projections.scenario]
- GIVEN a registry snapshot containing enabled and disabled actions
- WHEN TUI and Meteorite adapters project that snapshot into their local UI models
- THEN each projection uses the same action IDs, labels, shortcuts, category ordering, and enablement decisions while keeping rendering concerns outside `ratcore`.

### Requirement: Action conflict diagnostics
r[action_registry.conflicts] The system MUST report deterministic diagnostics for duplicate action IDs, malformed descriptors, and shortcut conflicts before renderer adapters activate actions.

#### Scenario: Conflicting shortcuts fail closed
r[action_registry.conflicts.scenario]
- GIVEN two enabled actions claim the same shortcut in the same mode or command scope
- WHEN the registry validates the contributors
- THEN validation reports the conflicting action IDs and shortcut scope, and projections do not emit an active ambiguous binding.

### Requirement: Workspace control projection
r[action_registry.workspace_control_projection] The system SHALL project workspace shell commands into action registry descriptors with stable IDs, labels, categories, shortcuts, enablement state, focus policy metadata, and deterministic diagnostics.

#### Scenario: Workspace command appears consistently
r[action_registry.workspace_control_projection.scenario]
- GIVEN a workspace shell command can be invoked from a keymap, menu, context menu, command palette, and shortcut help surface
- WHEN the action registry projects the command metadata
- THEN every surface receives the same action ID, label, category, shortcut, enablement state, focus policy metadata, and disabled-action diagnostic.

### Requirement: Keybinding editor model
r[action_registry.keybinding_editor_model] The system MUST provide a renderer-neutral keybinding editor model derived from action registry snapshots, default shortcuts, user overrides, command scopes, reserved binding policy, search/filter state, changed-state summaries, and deterministic diagnostics.

#### Scenario: Editor model reports malformed overrides
r[action_registry.keybinding_editor_model.scenario]
- GIVEN user shortcut overrides contain unknown action IDs, malformed modifiers, duplicate bindings, reserved bindings, or disabled action targets
- WHEN the keybinding editor model is built
- THEN it reports deterministic diagnostics while preserving valid action rows and default shortcut metadata.

### Requirement: Shortcut capture reducer
r[action_registry.shortcut_capture_reducer] The system MUST apply shortcut capture, validate, assign, clear, reset, and conflict-resolution commands as pure deterministic transforms without reading keyboard devices, DOM events, terminal events, files, or clocks.

#### Scenario: Conflicting shortcut is rejected
r[action_registry.shortcut_capture_reducer.scenario]
- GIVEN a user captures a shortcut already assigned to another enabled action in the same scope
- WHEN the reducer validates the rebind command
- THEN it reports the conflicting action IDs, preserves the previous accepted bindings, and exposes recovery actions for clear, reset, or choose another shortcut.

### Requirement: Keybinding editor projection
r[action_registry.keybinding_editor_projection] The system SHALL project command rows, categories, search matches, current shortcut text, default shortcut text, changed markers, recorder state, conflict callouts, reset actions, clear actions, and disabled diagnostics from the editor model.

#### Scenario: Filtered editor keeps diagnostics visible
r[action_registry.keybinding_editor_projection.scenario]
- GIVEN the editor is filtered by query and one matching command has a shortcut conflict
- WHEN projection rows are built
- THEN the matching command row includes current/default shortcut text, changed state, conflict diagnostics, and recovery actions without hiding unrelated global conflict summaries.

### Requirement: Keybinding editor renderer adapters
r[action_registry.keybinding_editor_renderer_adapters] The system SHOULD provide Meteorite and Subwayrat adapters that render the keybinding editor projection and normalize platform key capture into shared shortcut-capture inputs.

#### Scenario: Renderers share rebind validation
r[action_registry.keybinding_editor_renderer_adapters.scenario]
- GIVEN Meteorite and Subwayrat capture equivalent keybinding edits for the same action and scope
- WHEN each adapter normalizes input and calls the shared reducer
- THEN both produce equivalent accepted bindings, diagnostics, changed-state summaries, and recovery actions while displaying platform-specific key labels locally.

### Requirement: Desktop menu schema
r[action_registry.desktop_menu_schema] The system MUST define renderer-neutral desktop menu projection data for menu bars, context menus, submenus, separators, groups, accelerators, mnemonics, checked items, radio items, disabled reasons, action IDs, and deterministic ordering.

#### Scenario: Nested menu projection preserves action identity
r[action_registry.desktop_menu_schema.scenario]
- GIVEN a registry contains file, edit, view, and pane actions with submenu grouping, separators, checked state, and shortcuts
- WHEN the desktop menu projection is built
- THEN each renderable item preserves the shared action ID, label, shortcut, enabled state, checked/radio state, group membership, and menu hierarchy.

### Requirement: Desktop menu validation
r[action_registry.desktop_menu_validation] The system MUST report deterministic diagnostics for duplicate menu item IDs, malformed hierarchy, duplicate mnemonics within one menu scope, invalid radio groups, missing checked-state sources, and shortcut conflicts before renderer adapters activate menu actions.

#### Scenario: Duplicate mnemonic disables ambiguous activation
r[action_registry.desktop_menu_validation.scenario]
- GIVEN two enabled sibling menu items declare the same mnemonic
- WHEN desktop menu validation runs
- THEN it reports the conflicting item IDs and projects the ambiguous mnemonic as inactive so renderers cannot activate the wrong action.

### Requirement: Desktop menu focus projection
r[action_registry.desktop_menu_focus_projection] The system SHALL project desktop menu items into shared focus and accessibility metadata with roles, labels, active item, disabled state, shortcut text, submenu state, and activation eligibility.

#### Scenario: Disabled submenu item remains focus-visible
r[action_registry.desktop_menu_focus_projection.scenario]
- GIVEN a submenu contains enabled actions, disabled actions, separators, and checked items
- WHEN focus metadata is projected
- THEN disabled actionable items remain visible with disabled diagnostics, separators are skipped by traversal, and active focus never lands on hidden or separator-only rows.

### Requirement: Desktop menu renderer projection
r[action_registry.desktop_menu_renderer_projection] The system SHOULD provide Meteorite and Subwayrat renderer projections for menu bars, context menus, toolbars, and shortcut help surfaces using the same desktop menu schema.

#### Scenario: Renderers share desktop menu semantics
r[action_registry.desktop_menu_renderer_projection.scenario]
- GIVEN equivalent desktop menu projection data is consumed by Meteorite and Subwayrat
- WHEN each renderer displays menu bars, nested submenus, context menus, checked items, radio groups, and disabled entries
- THEN both expose the same action IDs, labels, accelerator text, mnemonic diagnostics, checked/radio state, and activation eligibility while styling locally.

### Requirement: Contextual action source adoption
r[action_registry.context_source_adoption] The system MUST record reviewed Qt and GPUI/Zed revisions or documentation snapshots, licenses, adopted action/focus/context concepts, rejected framework coupling, copied regions if any, and attribution obligations.

#### Scenario: Source-specific routing has provenance
r[action_registry.context_source_adoption.scenario]
- GIVEN contextual behavior is described as copied or adapted from Qt or GPUI/Zed
- WHEN provenance is reviewed
- THEN immutable source identity, applicable license, copied regions and notices, and rejected framework dependencies MUST be recorded before implementation is accepted.

### Requirement: Context resolution inventory
r[action_registry.context_inventory] The system MUST inventory action enablement and dispatch paths across keymaps, menus, command palettes, toolbars, semantic actions, pointer activation, and application callbacks and MUST identify duplicated or divergent contextual policy.

#### Scenario: Existing dispatch bypass remains visible
r[action_registry.context_inventory.scenario]
- GIVEN a command surface computes enablement or invokes a callback without the shared resolver
- WHEN the inventory is validated
- THEN the bypass MUST be classified with evidence and a next action rather than counted as contextual parity.

### Requirement: Action context model
r[action_registry.context_model] The system MUST define renderer-neutral action contexts and handler registrations with stable typed identities, generation, parent and focus association, active/visible/enabled state, modal metadata, bounded typed facts, action identity, owner context, priority, propagation, and disabled reason without executable callbacks.

#### Scenario: Invalid context graph fails atomically
r[action_registry.context_model.scenario]
- GIVEN contexts or registrations contain duplicate IDs, cycles, missing parents, stale focus links, contradictory modal roots, malformed facts, unknown actions, or invalid propagation
- WHEN validation runs
- THEN deterministic diagnostics MUST reject the invalid records without changing the previous accepted routing snapshot.

### Requirement: Bounded context predicates
r[action_registry.context_predicates] The system SHALL provide a bounded pure predicate vocabulary for action applicability, including logical composition, typed fact presence/equality, context kind, focus/ancestor, and action-state checks, with validated depth, node count, and value types.

#### Scenario: Predicate cannot execute arbitrary behavior
r[action_registry.context_predicates.scenario]
- GIVEN a predicate is malformed, exceeds complexity limits, references unknown typed facts, or requests arbitrary code/string evaluation
- WHEN it is validated or evaluated
- THEN the predicate MUST fail with deterministic diagnostics and MUST NOT execute application or renderer behavior.

### Requirement: Deterministic contextual action resolution
r[action_registry.context_resolution] The system MUST resolve an action request over a validated active context chain by action identity, applicability, enablement, nearest eligible context, same-context priority, explicit propagation, and modal policy and MUST reject unresolved equal-priority ambiguity.

#### Scenario: Focused owner overrides application fallback
r[action_registry.context_resolution.scenario]
- GIVEN a focused content context and an application ancestor both register one action
- WHEN the focused registration is eligible
- THEN resolution MUST select it; when it is ineligible, propagation policy MAY select the ancestor, and equal-priority registrations at one winning context MUST produce an ambiguity diagnostic rather than depend on insertion order.

### Requirement: Shared route probe and invocation
r[action_registry.context_probe] Menus, palettes, toolbars, keymaps, pointer targets, shortcut help, and semantic actions MUST derive contextual enablement from a non-executing route probe, and invocation MUST revalidate the route against an observed context generation before execution.

#### Scenario: Stale enabled action does not hit the wrong pane
r[action_registry.context_probe.scenario]
- GIVEN a surface displayed an enabled action before focus, modal, registration, or pane state changed
- WHEN activation arrives with the stale generation
- THEN invocation MUST reject or re-resolve according to explicit policy, MUST NOT execute the stale target, and MUST return deterministic provenance and diagnostics.

### Requirement: Workspace contextual routing pilot
r[action_registry.context_workspace_pilot] The system SHALL pilot contextual routing with application, workspace, pane, content, and modal contexts using representative close, find, select, refresh, palette, and dismiss actions.

#### Scenario: Modal and pane policies compose
r[action_registry.context_workspace_pilot.scenario]
- GIVEN overlapping pane, content, application, and modal handlers
- WHEN focus and modal state change
- THEN accepted routes, blocked routes, fallbacks, enablement, and diagnostics MUST follow the shared context and propagation policy without renderer-specific callback selection.

### Requirement: Contextual renderer adapters
r[action_registry.context_renderer_adapters] Renderer and application shells SHALL normalize physical activation into shared requests, consume accepted route targets, and execute local typed messages or effects only after pure resolution, while keeping callbacks, framework contexts, events, windows, and task ownership outside Ratcore.

#### Scenario: Command surfaces invoke the same target
r[action_registry.context_renderer_adapters.scenario]
- GIVEN equivalent current state and an action invoked through a keybinding, menu, palette, pointer, or semantic adapter
- WHEN each path resolves
- THEN every path MUST produce the same accepted registration/context target or disabled diagnostic before shell-owned execution.

### Requirement: Contextual action replay
r[action_registry.context_replay] The system SHOULD publish deterministic route-probe and invocation replay evidence containing action, context chain, generation, target provenance, propagation decision, enablement, runtime message identity, and diagnostics.

#### Scenario: Replay delegates to production resolution
r[action_registry.context_replay.scenario]
- GIVEN a workspace contextual action script
- WHEN replay and mounted adapters process it
- THEN replay MUST call the production resolver and MUST NOT independently choose target contexts or handlers.

### Requirement: Contextual routing boundary
r[action_registry.context_boundary] Context graph validation, predicate evaluation, route probing, and resolution in Ratcore MUST remain pure in-memory behavior without callbacks, closures, Qt, GPUI/Zed, Dioxus, Iced, Ratatui, DOM, terminal, window, executor, filesystem, process, network, or clock dependencies.

#### Scenario: Resolver does not execute handlers
r[action_registry.context_boundary.scenario]
- GIVEN a valid contextual action request
- WHEN Ratcore resolves it
- THEN the result MUST contain only typed route/provenance data or diagnostics, and any update or effect execution MUST occur afterward in the owning application shell.

### Requirement: Contextual routing verification
r[action_registry.context_verification] The contextual routing pilot MUST have paired graph, predicate, resolution, probe/invocation, workspace, renderer-adapter, replay, framework-boundary, source-adoption, focused package, and dependency-direction evidence before acceptance.

#### Scenario: Verification detects resolver bypass
r[action_registry.context_verification.scenario]
- GIVEN one command surface or renderer still chooses handlers or enablement outside the production resolver
- WHEN closeout evidence is reviewed
- THEN the bypass MUST remain an explicit gap and the affected contextual parity claim MUST NOT be complete.
