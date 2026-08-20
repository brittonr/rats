# Nested modal focus frames

`ratcore::focus::FocusGraph` now stores each open modal as one aligned frame — typed scope identity plus the focus snapshot observed before entry — instead of a split `modal_scope` field and a flat restore list. Only the top frame is the active trap; closing it removes exactly one stack edge and reactivates the next lower trap.

Accepted requirements are in `.cairn/specs/focus-accessibility/spec.md`; implementation history is archived with `support-nested-modal-focus`.

## Source and dependency record

Revision `ff399f23dda05751c4774d1d13a8421473db0fdc` of `kristoferlund/ratcn` was reviewed as an MIT-licensed behavioral reference for `runtime/modal.rs` stack semantics. Rats keeps its own types, diagnostics, and transition rules. No source region was copied, so no MIT notice distribution obligation was triggered, and the `ratcn` runtime, component traits, and panic policy remain unadopted.

No dependency changed. Renderer adapters, dialog payloads, authorization, and effects remain outside Ratcore.

## Modal frame model

r[focus_accessibility.modal_stack]

`ModalFrame { scope, saved_focus }` enters and leaves the graph as one unit. `modal_frames()` returns the complete open order bottom-first as a read-only projection; `modal_scope()` remains the top-frame compatibility view and keeps returning the same single-modal answers. Traversal, direct focus, activation, and contextual focus checks use only the top frame as the trap.

Entry (`enter_modal(&mut self, ..) -> Result<FocusTransition, FocusError>`) validates scope existence, modal classification, duplicate policy, and target eligibility before any mutation:

- missing scope → `UnknownScope`;
- scope not classified modal → `ScopeNotModal`;
- scope already open below the top → `DuplicateModalScope` naming that scope;
- no eligible target inside the scope → `NoEligibleTarget`;
- re-entering the current top scope is idempotent: no second frame is stacked and the saved snapshot is never replaced.

Because the methods now borrow the graph mutably and validate before mutation, every rejection returns the graph byte-for-byte unchanged — the pre-change by-value API dropped the whole graph on the error paths.

Close (`leave_modal`) removes only the top frame. The saved focus is restored when it still exists, is eligible, and is inside the restored boundary; otherwise the first eligible target inside that boundary is selected and `FocusTransition::fallback` records the fallback. When no eligible target exists, the frame is restored and the close is rejected without partial mutation (`NoEligibleTarget`). Closing an empty stack returns `NoActiveModal` and preserves focus. Validation rejects graphs whose open frames reference missing or non-modal scopes.

## Validation

Focused commands (repository root):

```bash
./subwayrat/.cargo-check.sh test -p ratcore
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh downstream-authority
./subwayrat/.cargo-check.sh check -p rat-widgets -p met-widgets -p rat-ratzilla
```

- Pre-change failure: `closing_upper_modal_restores_lower_modal_trap` failed with `modal_scope() == None` after closing the upper modal — the lower dialog's trap was destroyed while it was still open (`left: None, right: Some("dialog")`).
- Post-change: 20 attention tests cover two-level and three-level close order with exact restored focus and boundary, frame projection alignment, idempotent top re-entry with snapshot preservation, duplicate-lower/missing/non-modal/empty entry rejections with full state preservation, close-without-open rejection, stale saved focus fallback in base and lower-modal boundaries (including a sibling-modal construction that discriminates boundary containment from order-first selection), rejected close without partial mutation, and non-modal frame validation.
- Full ratcore suite: 585 + 28 integration tests pass.
- No workspace caller outside ratcore's own tests used `enter_modal`, `leave_modal`, `FocusTransition` construction, `modal_scope` mutation, or `restore_stack`; the two signature changes are contained. `rat-widgets`, `met-widgets`, and `rat-ratzilla` compile unchanged.
- Compatibility: `modal_scope()` keeps returning the top scope, so contextual-action validation (`action/contextual/validation/focus.rs`) and renderer adapters observe the same single-modal behavior; nested state is observable only through the new read-only projection.

Focus fallback can change an announcement for a restored modal; adapter fixtures that bind announcements record the accepted transition through the same `FocusTransition` values as before, with `fallback: false` on every non-modal path.
