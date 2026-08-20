## Context

`SearchableSelect` stores `is_open` and `search_term` in Dioxus signals. It computes filtered strings during render. Event closures decide focus, blur, query changes, Escape reset, Enter selection, and pointer selection.

Subwayrat `SelectListModel` stores strings and a selected index. These surfaces share selection behavior, but their text input, overlay, and focus mechanics differ.

## Decisions

### 1. Define a listbox family, not a generic collection framework

**Choice:** Ratcore receives listbox-specific model, message, transition, intent, projection, and diagnostic types.

The implementation reuses accepted identity, matching, viewport, tabs-selection, and prompt logic only when policy and authority match.

**Rationale:** Similar collection types do not have identical selection, acceptance, or text-session behavior.

### 2. Use stable option identities

**Choice:** Each option has a stable `ListboxOptionId`, label, disabled state, hidden state, and optional caller payload identity. The model stores catalog generation, active option identity, open state, query, and explicit policy.

The selected value remains caller-controlled. The reducer receives `CommitSelection` after the caller accepts a proposal.

**Rationale:** Index-only state becomes stale after filtering, reorder, insert, or removal.

### 3. Separate query state from text control mechanics

**Choice:** The model stores committed semantic query text and applies bounded replacement messages. Dioxus retains composition, selection ranges, caret, focus, and DOM input lifetime.

Uncommitted composition never becomes a reducer query. Terminal text editing uses its existing normalized text boundary.

**Rationale:** Search policy is shared. Physical text control behavior is renderer-owned.

### 4. Make navigation and acceptance explicit

**Choice:** Messages cover open, close, replace query, previous, next, first, last, focus option, activate, cancel, commit selection, and replace catalog.

Policy defines wrapping, disabled traversal, exact-match preference, query reset after close, blur behavior, and selection commit order.

**Rationale:** Current closures hide these policy choices and do not support complete active-option navigation.

### 5. Keep blur in the adapter

**Choice:** A browser blur event maps to one semantic close or cancel message after the adapter classifies related focus and pointer activation order.

The reducer does not receive DOM event order or timers. Mounted tests prove pointer selection is not lost to blur.

**Rationale:** Browser focus order is a renderer fact, but its semantic outcome must remain deterministic.

### 6. Return typed proposals

**Choice:** Activation returns `SelectionProposed(ListboxOptionId)`. The caller commits accepted selection through a later message.

The transition can also return close, cancel, and announcement events. It does not execute callbacks or load option payloads.

**Rationale:** Reusable selection behavior cannot authorize application state changes.

### 7. Project listbox semantics

**Choice:** The projection exposes control, popup, option, empty-result, and caller-slot parts. It includes active and selected facts, position, set size, disabled state, actions, and semantic relationships.

Adapters consume this projection. They retain markup, cells, scrolling, focus calls, and content rendering.

**Rationale:** Keyboard state and accessibility state must use one accepted source.

### 8. Pilot two adapters

**Choice:** Meteorite `SearchableSelect` and one Subwayrat `SelectList` path use the shared reducer. Other list widgets remain explicit candidates.

The Meteorite adapter can use `use_command_model`. The Subwayrat adapter can store the plain model directly.

**Rationale:** Two real consumers provide enough evidence without a wholesale widget rewrite.

## Validation Strategy

- Validate duplicate, empty, stale, oversized, disabled-selected, and no-eligible catalogs.
- Test query, traversal, wrap policy, activation, cancellation, controlled commit, and replacement repair.
- Test browser focus, blur, composition, pointer, and keyboard normalization at the adapter edge.
- Compare model, intent, projection, semantics, and diagnostics across the two adapters.
- Run focused package, dependency, formatting, lint, mounted evidence, and Cairn checks.

## Risks

- Searchable select and popup list behavior are not identical. Configuration must expose only real policy differences.
- Controlled selection can create callback ordering errors. Tests must specify proposal, callback, commit, and close order.
- Whole-model signals can cost more for large catalogs. Catalog bounds and projections must remain explicit.
