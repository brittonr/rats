# Action Registry Specification Delta

## Purpose

Adds renderer-neutral layered key-sequence resolution, multiple bindings per action, sequence editing, and inspectable binding provenance without moving physical events or handler execution into Ratcore.

## ADDED Requirements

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
