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

### Requirement: Emacs key-sequence source adoption record

r[action_registry.key_sequence_source_adoption] The system MUST record a reviewed immutable GNU Emacs source or documentation identity, applicable license, adopted key-sequence, keymap-layer, transient-map, and self-documentation concepts, rejected Lisp/runtime coupling, copied regions if any, and attribution obligations before behavior is represented as an Emacs adaptation.

#### Scenario: Emacs behavior is adapted without hidden code copying

r[action_registry.key_sequence_source_adoption.scenario]
- GIVEN GNU Emacs informs key-sequence behavior
- WHEN source-adoption evidence is reviewed
- THEN the evidence MUST distinguish independently implemented semantics from copied material, MUST preserve explicitly approved notices for any copied region, and MUST reject undocumented GPL implementation copying or Emacs runtime coupling.

### Requirement: Key-sequence compatibility inventory

r[action_registry.key_sequence_inventory] The system MUST inventory shortcut storage, parsing, capture, display, projection, and dispatch across Ratcore, `rat-keymap`, command surfaces, renderers, and replay before selecting the authoritative sequence and binding model.

#### Scenario: Duplicate shortcut authority remains visible

r[action_registry.key_sequence_inventory.scenario]
- GIVEN a shortcut field, renderer map, editor override, or replay adapter independently chooses binding semantics
- WHEN the inventory is validated
- THEN the path MUST be classified with ownership, compatibility impact, bypass risk, and next action rather than silently counted as shared resolution.

### Requirement: Renderer-neutral logical key sequences

r[action_registry.logical_key_model] The system MUST define renderer-neutral logical keystrokes and bounded non-empty key sequences with deterministic equality, ordering, validation, and canonical modifier semantics without storing renderer event or display types.

#### Scenario: Malformed or unsupported sequence fails closed

r[action_registry.logical_key_model.scenario]
- GIVEN a sequence is empty, excessive, contains malformed or duplicate modifiers, uses an unsupported logical token, or attempts to treat uncommitted text composition as a shortcut
- WHEN the sequence is validated
- THEN it MUST return deterministic diagnostics and MUST NOT enter an accepted binding catalog or invoke an action.

### Requirement: Validated action binding catalog

r[action_registry.binding_catalog] The action system MUST separate descriptors from a validated binding catalog containing stable binding identity, action identity, bounded sequence, source and override provenance, layer association, enablement, and zero-to-many bindings per action.

#### Scenario: Invalid catalog preserves the previous snapshot

r[action_registry.binding_catalog.scenario]
- GIVEN a candidate catalog has duplicate binding IDs, unknown action or layer references, equal-precedence duplicate sequences, exact-versus-prefix conflicts, malformed overrides, reserved conflicts, or excessive limits
- WHEN catalog validation runs
- THEN deterministic diagnostics MUST reject the invalid candidate atomically and preserve the previous accepted binding snapshot.

### Requirement: Deterministic layered key resolution

r[action_registry.layered_key_resolution] The system MUST resolve sequences through an explicit validated active layer stack and accepted context generation using deterministic precedence, shadowing, transient/modal policy, and action enablement inputs without selecting or executing an action handler.

#### Scenario: Focused layer wins without insertion-order behavior

r[action_registry.layered_key_resolution.scenario]
- GIVEN focused, pane, workspace, application, and optional transient layers contain overlapping exact bindings or prefixes
- WHEN the resolver evaluates a logical sequence
- THEN the highest eligible layer MUST determine the exact or pending-prefix result, lower layers MUST remain inspectably shadowed, and unresolved equal precedence MUST produce ambiguity rather than depend on registration order.

### Requirement: Generation-bound pending sequence reducer

r[action_registry.key_sequence_reducer] The system MUST represent pending sequence state and stroke, cancel, explicit expire, reset, and accepted snapshot replacement as pure deterministic transitions bound to the observed binding/context generation.

#### Scenario: Context change cannot complete a stale prefix

r[action_registry.key_sequence_reducer.scenario]
- GIVEN a prefix is pending for one accepted focus, modal, transient-layer, or catalog generation
- WHEN that generation changes before the next stroke or expiry message
- THEN the reducer MUST cancel, repair, or reject according to documented fail-closed policy, MUST NOT invoke the stale binding, and MUST return deterministic state and diagnostics without reading a clock.

### Requirement: Key resolution and action routing boundary

r[action_registry.key_sequence_dispatch_boundary] A resolved binding MUST return action identity and binding provenance for subsequent production contextual route probing or invocation, and MUST NOT contain or execute callbacks or bypass generation and enablement checks.

#### Scenario: Bound but disabled differs from unbound

r[action_registry.key_sequence_dispatch_boundary.scenario]
- GIVEN one logical sequence resolves to an action whose current contextual route is disabled or unhandled and another sequence has no binding
- WHEN each is processed
- THEN the first MUST report binding and route provenance plus the route diagnostic, the second MUST report an unbound sequence, and neither path may directly execute a renderer callback.

### Requirement: Binding introspection projections

r[action_registry.binding_introspection] The system SHALL project describe-sequence, pending continuation, where-is-action, winning and shadowed layer, source/default/override provenance, conflict, and renderer capability information from the accepted production catalog and resolver state.

#### Scenario: Help explains the actual winning binding

r[action_registry.binding_introspection.scenario]
- GIVEN an action has several bindings and one is shadowed, disabled, stale, ambiguous, or unsupported by a renderer
- WHEN help or key introspection is projected
- THEN it MUST identify the accepted winner and reasons for every non-winning relevant binding consistently with production resolution.

### Requirement: Sequence-aware keybinding editing

r[action_registry.keybinding_editor_sequences] The keybinding editor MUST capture and apply complete sequence add, replace, clear, and reset operations atomically, support multiple bindings per action according to explicit policy, and preserve documented one-chord compatibility.

#### Scenario: Prefix conflict does not partially edit bindings

r[action_registry.keybinding_editor_sequences.scenario]
- GIVEN a captured sequence conflicts as an exact binding, prefix, reserved sequence, unsupported stroke, stale generation, or excessive sequence
- WHEN an edit is applied
- THEN the editor MUST preserve the prior accepted catalog, report conflicting binding/action/layer provenance and recovery actions, and MUST NOT commit a partial stroke sequence.

### Requirement: Renderer key-sequence adapters

r[action_registry.key_sequence_adapters] Renderer shells SHALL normalize supported physical key events into shared logical keystrokes, consume resolver outcomes, and render platform-local sequence labels while reporting unavailable key capabilities explicitly.

#### Scenario: Renderer parity does not invent unavailable keys

r[action_registry.key_sequence_adapters.scenario]
- GIVEN terminal, browser, and native targets expose different Meta, Super, location, repeat, dead-key, or composition data
- WHEN adapters normalize and display bindings
- THEN supported equivalent inputs MUST resolve to equivalent logical sequences, unavailable facts MUST remain diagnosed or unsupported, and renderer-specific event objects MUST remain outside Ratcore.

### Requirement: Key-sequence replay evidence

r[action_registry.key_sequence_replay] The system SHOULD publish deterministic replay evidence using the production sequence reducer and contextual action router for prefix, continuation, precedence, transient, focus/modal change, cancellation, explicit expiry, unbound, blocked, and stale behavior.

#### Scenario: Replay cannot reimplement key resolution

r[action_registry.key_sequence_replay.scenario]
- GIVEN a layered key-sequence replay fixture
- WHEN the fixture processes logical strokes and action activation
- THEN it MUST delegate sequence resolution and routing to production cores and MUST reject an adapter that chooses a binding, layer, or handler independently.

### Requirement: Key-sequence purity boundary

r[action_registry.key_sequence_boundary] Logical key validation, binding catalog construction, layered resolution, pending sequence transitions, and introspection in Ratcore MUST remain pure in-memory behavior without Crossterm, Ratatui, DOM, Dioxus, Iced, keyboard-layout, callback, timer, terminal, executor, filesystem, process, network, or Emacs runtime dependencies.

#### Scenario: Expiry and execution remain shell-owned

r[action_registry.key_sequence_boundary.scenario]
- GIVEN a sequence is pending and later resolves or expires
- WHEN Ratcore evaluates the explicit input
- THEN it MUST return only accepted state, action/provenance data, or diagnostics, while waiting, physical event collection, route execution, and effects remain in renderer or application shells.

### Requirement: Layered key-sequence verification

r[action_registry.key_sequence_verification] The change MUST publish source-adoption, compatibility inventory, catalog, resolver, pending-state, routing-boundary, introspection, editor, adapter, replay, dependency-direction, and focused package evidence before layered key sequences are accepted.

#### Scenario: Verification exposes incomplete migration

r[action_registry.key_sequence_verification.scenario]
- GIVEN one command surface still treats an action shortcut field or renderer keymap as an independent authority
- WHEN closeout evidence is reviewed
- THEN the bypass MUST remain an explicit compatibility gap and the affected shared key-resolution claim MUST NOT be complete.
