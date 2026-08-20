# Focus Accessibility Specification Delta

## Purpose

Defines nested modal focus frames, top-layer trapping, deterministic restoration, and compatibility behavior.

## ADDED Requirements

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
