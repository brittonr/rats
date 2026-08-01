## Phase 1: Source, compatibility, and dispatch inventory

- [ ] [serial] r[action_registry.key_sequence_source_adoption] Record a pinned GNU Emacs source/documentation identity, license, key-sequence/keymap/transient/self-documentation concepts, rejected runtime coupling, copied regions if any, and attribution obligations.
- [ ] [parallel] r[action_registry.key_sequence_source_adoption.scenario] Prove implementation is independently authored or preserve the explicitly approved notices for copied material; reject undocumented GPL source copying.
- [ ] [serial] r[action_registry.key_sequence_inventory] Inventory shortcut fields, key parsing/capture, keymap ownership, projection, dispatch, and display paths across Ratcore, `rat-keymap`, command surfaces, renderers, and replay.
- [ ] [parallel] r[action_registry.key_sequence_inventory.scenario] Identify duplicate authorities, direct callback bypass, one-shortcut assumptions, Crossterm leakage, hash-order dependence, and unavailable renderer key capabilities with evidence and next actions.

## Phase 2: Logical keys, sequences, and catalogs

- [ ] [serial] r[action_registry.logical_key_model] Add renderer-neutral logical key and bounded non-empty sequence values plus deterministic validation and formatting inputs without renderer event types.
- [ ] [parallel] r[action_registry.logical_key_model.scenario] Test empty/excessive sequences, malformed modifiers, unsupported tokens, duplicate modifiers, text/IME exclusion, and canonical equality/order.
- [ ] [serial] r[action_registry.binding_catalog] Add stable binding identities, zero-to-many action bindings, source/default/override provenance, layer references, enablement, limits, and atomic catalog validation.
- [ ] [parallel] r[action_registry.binding_catalog.scenario] Reject duplicate IDs, unknown action/layer references, exact-prefix conflicts, equal-precedence duplicates, excessive fan-out, malformed overrides, and conflicting reserved sequences without replacing the accepted catalog.

## Phase 3: Layered resolver and sequence state

- [ ] [serial] r[action_registry.layered_key_resolution] Resolve bindings through explicit active layers and contextual generations with deterministic precedence, shadowing, transient/modal behavior, and no handler selection.
- [ ] [parallel] r[action_registry.layered_key_resolution.scenario] Test focused override, application fallback, higher prefix shadowing, disabled layer, transient activation, modal boundary, equal-precedence ambiguity, and insertion-order independence.
- [ ] [serial] r[action_registry.key_sequence_reducer] Add pure pending-sequence state and stroke/cancel/expire/reset/snapshot-replacement messages with generation-bound outcomes.
- [ ] [parallel] r[action_registry.key_sequence_reducer.scenario] Test resolve, pending continuations, cancellation, explicit expiry, unbound input, stale generation, catalog/context replacement, unsupported key, and prior-state preservation on rejection.
- [ ] [serial] r[action_registry.key_sequence_dispatch_boundary] Pass resolved `ActionId` and provenance through production contextual route probe/invocation and typed shell execution.
- [ ] [parallel] r[action_registry.key_sequence_dispatch_boundary.scenario] Distinguish unbound input from bound-but-disabled/unhandled actions and reject adapters that execute callbacks directly from a binding.

## Phase 4: Introspection, editing, and adapters

- [ ] [serial] r[action_registry.binding_introspection] Project describe-sequence, pending continuations, where-is-action, winning/shadowed layers, source/override provenance, conflict, and platform-support information from production state.
- [ ] [parallel] r[action_registry.binding_introspection.scenario] Verify introspection reports the same winner and disabled reason as resolution and does not hide shadowed, stale, ambiguous, or unsupported bindings.
- [ ] [serial] r[action_registry.keybinding_editor_sequences] Extend capture/edit models for complete sequences and multiple bindings with add/replace/clear/reset and compatibility migration.
- [ ] [parallel] r[action_registry.keybinding_editor_sequences.scenario] Test atomic conflict rejection, reserved sequence, stale capture, excessive length, prefix conflict, multiple binding changes, reset, and one-chord compatibility.
- [ ] [serial] r[action_registry.key_sequence_adapters] Normalize Subwayrat, Meteorite, and applicable native target events into logical strokes and project local display labels/capability diagnostics.
- [ ] [parallel] r[action_registry.key_sequence_adapters.scenario] Compare equivalent supported sequences while keeping backend-only repeat, location, IME, and unavailable modifier behavior renderer-owned.

## Phase 5: Replay and verification

- [ ] [serial] r[action_registry.key_sequence_replay] Add production-resolver replay fixtures for prefixes, continuations, layer precedence, transient maps, focus/modal generation change, cancellation, expiry, and resolved route provenance.
- [ ] [parallel] r[action_registry.key_sequence_replay.scenario] Reject stale generations, unsupported strokes, ambiguous catalogs, direct dispatch bypass, and replay models that reimplement prefix resolution.
- [ ] [parallel] r[action_registry.key_sequence_boundary] Prove Ratcore contains no Crossterm/DOM/Iced key events, callbacks, timers, keyboard-layout APIs, terminal handles, executors, or Emacs runtime/source dependencies.
- [ ] [parallel] r[action_registry.key_sequence_boundary.scenario] Resolve and expire pending sequences from explicit plain inputs while keeping waiting, physical event collection, routing execution, and effects shell-owned.
- [ ] [serial] r[action_registry.key_sequence_verification] Update action, keybinding, replay, invariant, parity, and compatibility evidence; run focused Ratcore, `rat-keymap`, affected renderer/showcase, metadata, format, hygiene/quality, dependency, and Cairn checks.
- [ ] [parallel] r[action_registry.key_sequence_verification.scenario] Keep every remaining independent shortcut authority or renderer resolver visible as an incomplete migration rather than a completed shared-resolution claim.
