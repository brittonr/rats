# Headless listbox model

<!-- r[impl listbox_model.inventory] -->
<!-- r[verify listbox_model.inventory.scenario] -->
<!-- r[verify listbox_model.verification] -->
<!-- r[verify listbox_model.verification.scenario] -->

Ratcore owns one bounded listbox behavior contract. Meteorite and Subwayrat use this contract through small adapters.

## Authority

| Fact | Owner | Rule |
| --- | --- | --- |
| Option payload and application meaning | Caller | Ratcore stores only stable IDs, labels, and availability facts. |
| Selected option | Caller | Activation emits `SelectionProposed`. It does not change selection. The caller validates the proposal and supplies the accepted selection later. |
| Active option, query, and open state | Ratcore reducer | Renderers send semantic messages. They do not implement a second traversal or filter model. |
| DOM events, IME state, focus, and blur classification | Meteorite adapter | These facts stay in the renderer. Only committed query text enters the reducer. |
| Terminal keys and drawing | Subwayrat adapter | Ratatui types do not enter Ratcore. |
| Effects and authorization | Application | A selection proposal does not authorize an effect. |

`ListboxOptionId` is a separate identity domain. Equal strings do not make it an application record ID or a DOM node ID. The semantic projection derives DOM-safe IDs in a different namespace.

## Model

`ListboxCatalog` validates an immutable catalog generation. `ListboxState` also advances a behavior generation after each accepted transition. Semantic projections use the behavior generation, so query and open-state changes cannot reuse a stale semantic generation. The catalog has these bounds:

- At most 512 options.
- At most 256 bytes for each ID and label.
- At most 1,024 bytes for the query.
- No duplicate option IDs.

An empty catalog and a catalog with only disabled options are valid. They project an explicit empty or unavailable state. A selected ID must exist and must be eligible.

`ListboxState` separates these facts:

- `selected`: caller-controlled accepted selection.
- `active`: reducer-controlled navigation target.
- `query`: committed search text.
- `is_open`: semantic popup state.
- `policy`: explicit wrap, exact-match, query-reset, and activation-close rules.

The reducer supports open, close, query replacement, previous, next, first, last, direct focus, activation, cancel, caller commit, catalog replacement, and policy replacement. Rejected messages do not change state. Navigation, direct focus, and changed-query messages that open a closed popup emit `Opened` before any `ActiveChanged` or `QueryChanged` event. Opening is `Accepted` and advances the semantic generation even if the active option does not change; repeating the same focus while already open remains `Ignored`.

Traversal preserves exact-match-first order with borrowed filtered options and clones only the destination ID. Direct focus and activation check the catalog option against availability and the committed query without cloning every eligible ID.

Catalog replacement is atomic. Its generation must increase. The reducer validates the new selected ID before it replaces any accepted fact. `CatalogReplaced` occurs before a dependent `ActiveChanged` repair event.

## Proposal and commit order

Activation uses this order:

1. The reducer accepts the active option.
2. The reducer emits `SelectionProposed`.
3. The renderer calls the application callback.
4. The application validates the proposal and updates its selected value.
5. The adapter supplies the new caller selection to Ratcore.

The reducer never updates `selected` in step 1. Escape and semantic cancel close the popup without changing caller selection.

## Projection and semantics

`project_listbox` is the only visual and semantic projection path. It returns:

- Control query, open state, and active-descendant ID.
- Popup visibility.
- Filtered option order.
- Active, selected, disabled, position, and set-size facts.
- Empty-state visibility.
- A `SemanticSnapshot` with `Listbox` and `Option` roles.

Visual options and semantic options come from the same projected vector. The projection does not store application payloads.

## Renderer adapters

### Meteorite

`SearchableSelect` uses the shared reducer for filtering, traversal, activation, cancellation, catalog synchronization, and semantic projection.

The adapter translates focus, blur, keyboard, pointer, input, and composition events. It keeps an IME composition flag locally. Intermediate composition input does not become a Ratcore query. The committed input event after composition end enters the reducer.

The component emits combobox, listbox, option, expanded, selected, disabled, controls, and active-descendant DOM attributes from the shared projection. Pointer handling focuses the option before activation, so a later blur cannot remove the proposal.

The existing `Vec<String>` property does not expose caller IDs. The compatibility adapter derives `option-<position>` IDs. Applications that reorder options while they are open, or that need durable record identity, must use the Ratcore model with their own IDs in a dedicated adapter.

### Subwayrat

`SelectListModel` keeps its public `items`, `selected`, and `visible` compatibility fields. Its navigation, activation, and render option list use the shared reducer and projection. Activation resolves the proposed ID to the shared catalog label, and popup height uses the same catalog count; edits to the legacy `items` field cannot change the selected result or hide projected options. It disables wrapping to preserve the previous terminal behavior.

When `visible` is false, the terminal adapter paints nothing and ignores navigation and activation. This does not close or rewrite the shared listbox: showing it again preserves the active option, and `projection()` still describes shared state rather than terminal visibility.

If the terminal popup is shorter than the option list, the adapter paints a window of projected options that includes the active option. This keeps the selected label visible without changing reducer state or keeping a second scroll offset.

The compatibility constructor also derives `option-<position>` IDs. The current static list has no catalog-replacement API. Direct writes to legacy public fields cannot update Ratcore state. New code should use model methods and `projection()`.

Terminal rendering is not terminal accessibility evidence. The semantic snapshot is available to a caller, but the current Ratatui adapter does not deliver it to a screen reader.

### Iced

`iced-widgets::listbox` owns one `ListboxState`. Its view draws a query field and one toggle that offers `Open` while the popup is closed and `Close` while it is open, then the projected options while the popup is visible. A typed character reaches the reducer as `ReplaceQuery`, which opens a closed popup. An option press sends `FocusOption` then `Activate`. A rejected focus is returned instead of activating, so an option that is absent, disabled, hidden, or filtered out never proposes whichever option was active. Listbox messages carry no generation, so stale input is rejected by identity rather than by generation. The adapter maps Arrow Up and Down, Home, End, Enter, and Escape, and leaves Space and printable characters to the query field.

`ListboxMessage::Typeahead(char)` is the non-editable-listbox path: it moves the active identity to the next eligible, currently filtered option whose label starts with the character, wrapping at the end, and skips disabled and hidden options. The editable Meteorite combobox keeps printable characters in its query field; it now sets `aria-autocomplete="list"` and `aria-haspopup="listbox"`, and Home/End move the text caret instead of the active option.

## Evidence

Run the focused checks from the repository root:

```text
./subwayrat/.cargo-check.sh test -p ratcore listbox
./subwayrat/.cargo-check.sh test -p met-widgets searchable_select
./subwayrat/.cargo-check.sh test -p rat-widgets select_list
./tools/check-browser-accessibility-runtime.sh
```

The Ratcore tests cover traversal, filtering, exact-match policy, proposal/commit order, cancel, disabled and empty catalogs, stale and invalid replacement, event order, bounds, and semantic validation.

The Meteorite tests cover keyboard and pointer adapter order and caller-controlled catalog synchronization. The exact Chromium receipt adds mounted keyboard, pointer, Escape, composition, role, active-descendant, and callback-count evidence for `SearchableSelect`.

The Subwayrat tests cover terminal movement, highlighting, hidden rendering, and tiny geometry. Strict no-dependency Clippy passes for `rat-widgets`. The existing `headless-components` aggregate remains blocked by unrelated pre-existing `met-widgets/src/tabs.rs` formatting drift. Whole-package strict Clippy remains blocked by 336 existing Ratcore findings and 26 existing `met-widgets` findings outside this slice. The quality gate reports 26 existing `rat-glyph` findings and no finding in a changed listbox file. Repository traceability coverage also reports zero references because its current evidence profile scans only `crates/` and `tools/`, not the workspace's `ratcore/`, `meteorite/`, `subwayrat/`, or `docs/` paths. The source includes local markers, but this existing profile defect remains non-passing. This change does not alter a lint baseline or policy.

No claim extends to other browser engines, screen readers, native accessibility APIs, physical input, or downstream applications.
