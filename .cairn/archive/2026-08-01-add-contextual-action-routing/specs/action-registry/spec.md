# Action Registry Specification Delta

## Purpose

Adds renderer-neutral contextual action resolution for IDE-style focus, modal, pane, and application command ownership.

## ADDED Requirements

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
