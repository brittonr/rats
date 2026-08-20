## Phase 1: Inventory and failing sequence

- [x] [serial] r[focus_accessibility.modal_stack] Inventory focus, dialog, overlay, semantic, contextual-action, and adapter assumptions about one active modal.
- [x] [parallel] r[focus_accessibility.modal_verification.scenario] Add lower-modal, upper-modal, close-upper regression evidence. Run it and record the pre-change lost-trap failure.
- [x] [serial] r[focus_accessibility.modal_verification] Record the pinned `ratcn` modal reference, MIT terms, copied regions, rejected coupling, and notice result.

## Phase 2: Modal frame model

- [x] [serial] r[focus_accessibility.modal_stack.scenario] Add typed modal frames that align scope identity with the saved focus snapshot.
- [x] [serial] r[focus_accessibility.modal_entry] Validate scope existence, modal classification, duplicates, and eligible targets before stack mutation.
- [x] [parallel] r[focus_accessibility.modal_entry.scenario] Test missing, non-modal, empty, duplicate-lower, and invalid upper-modal entry with full state preservation.
- [x] [serial] r[focus_accessibility.modal_lifecycle] Define idempotent top entry, rejected lower duplication, and rejected empty close.
- [x] [parallel] r[focus_accessibility.modal_lifecycle.scenario] Prove repeated top entry does not replace the original saved focus.

## Phase 3: Traversal and restoration

- [x] [serial] r[focus_accessibility.modal_top_boundary] Apply the top modal to traversal, direct focus, activation, semantic actions, and contextual focus checks.
- [x] [parallel] r[focus_accessibility.modal_top_boundary.scenario] Test modal escape from the top to lower and base controls.
- [x] [serial] r[focus_accessibility.modal_restoration] Close one frame at a time and reactivate the next lower modal boundary.
- [x] [parallel] r[focus_accessibility.modal_restoration.scenario] Test two-level and three-level restoration order with exact accepted focus.
- [x] [serial] r[focus_accessibility.modal_fallback] Add typed fallback when saved focus is missing, hidden, disabled, or outside the restored boundary.
- [x] [parallel] r[focus_accessibility.modal_fallback.scenario] Test stale target fallback inside lower-modal and base boundaries.

## Phase 4: Compatibility and evidence

- [x] [serial] r[focus_accessibility.modal_boundary] Preserve `modal_scope()` as the top-frame view and add a bounded read-only stack projection.
- [x] [parallel] r[focus_accessibility.modal_boundary.scenario] Prove renderer focus application and dialog action authorization remain separate operations.
- [x] [parallel] r[focus_accessibility.modal_verification] Run Ratcore, adapters, semantics, contextual actions, downstream authority, dependency, format, Clippy, and Cairn checks.
