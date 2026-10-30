# Menu and dialog interaction models

Ratcore now provides separate pure menu and dialog interaction families. They share transition conventions, but they do not share one state type.

## Ownership inventory

| Path or fact | Canonical owner | Migration and evidence |
|---|---|---|
| Menu item hierarchy, generation, focus, open path, disabled state | Ratcore `MenuModel` | `rat-chrome` converts immutable projections; reducer tests cover nested traversal |
| Menu item and action identity | Ratcore descriptors | Applications keep payload maps keyed by `MenuActionId`; labels are display only |
| Context-menu visibility and dismissal | Ratcore model for migrated paths | Terminal and browser shells translate open, backdrop, Escape, and activation input |
| Dialog controls, generation, focus, modal and dismissal policy | Ratcore `DialogInteractionModel` | `rat-chrome` converts dialog projections; controlled browser wrappers keep open execution local |
| Leader-key command hierarchy | Existing Ratcore leader model | `met-leaderkey` remains a renderer adapter; this change does not replace leader command policy |
| Overlay trigger and focus-return target | Ratcore stable facts | Renderers execute `FocusRequest` and `FocusReturn`; Ratcore stores no native handles |
| Terminal geometry, buffers, styles, popup collision | `rat-chrome` | Excluded from Ratcore |
| DOM portals, event lifetimes, focus traps, CSS | Meteorite and Dioxus | Excluded from Ratcore |
| Callback and command payload lookup | Application or renderer adapter | `ContextMenuItem::execute_intent` verifies current item and action identities before callback |
| Application authorization and effects | Application | Activation intents do not grant authority |

Included production slices are Ratcore menu/dialog models, `rat-chrome` menu/dialog projection adapters, Meteorite context-menu payload resolution, existing controlled `met-overlay` wrappers, and the existing `met-leaderkey` Ratcore boundary.

Tooltips, popovers, palettes, operating-system menus, mobile navigation, geometry, animation, and visual parity remain outside this change.

## Menu policy

A menu catalog is a flat list with stable item identity, optional parent submenu, sibling order, label, explicit kind, enabled state, and optional stable action identity.

Validation rejects duplicate item or action identities, duplicate sibling order, missing or non-submenu parents, cycles, depth above 16, more than 1,024 items, invalid separators, and excessive identity or label text. A failed or stale replacement preserves the complete previous model.

Opening focuses the first eligible root item. Next and previous wrap within the current level. First, last, direct focus, and pointer focus use the same eligibility rule. Separators and disabled entries cannot receive focus or activate.

Entering a submenu focuses its first eligible child. Leaving returns focus to the parent. Activation returns a typed action proposal. With default policy, ordered intents are:

1. menu activation;
2. dismissal reason;
3. caller-controlled close request;
4. focus return to the trigger, when supplied.

The reducer never executes a callback and never returns a label as action identity.

## Dialog policy

A dialog catalog has a stable generation, title, and ordered stable controls. Controls are action, accept, or cancel kinds. Each optional action uses a stable `DialogActionId`.

The caller controls open state through `SyncOpen`. Opening requests focus for the first enabled control. External close, accept, cancel, Escape, backdrop, and close-button behavior produce explicit dismissal reasons and ordered close and focus-return intents.

The default dialog is modal, allows Escape and close-button dismissal, and rejects backdrop dismissal. Renderers own native focus traps and report unsupported operations outside Ratcore.

Replacement must advance generation and pass identity, action, order, text, and control-count validation. Invalid replacement preserves open state and focus.

## Projection and semantics

`project_menu` returns the accepted current level, stable order, hierarchy, focus, enabled state, action identity, role, position, set size, and submenu relationship.

`project_dialog` returns accepted open, active, modal, title, control, focus, action, order, set-size, and relationship facts.

Visual and accessibility adapters consume these projections. They do not implement separate traversal policy.

## Compatibility

`rat-chrome::menu_items_from_projection` and `dialog_model_from_projection` preserve existing terminal rendering models while shared state moves to Ratcore.

Meteorite `ContextMenuItem::new_typed` stores stable item and action identities beside a renderer-local payload. `execute_intent` executes only when an accepted `MenuActivation` matches both identities. The old constructor and direct execution method remain deprecated compatibility paths.

`met-overlay` remains caller-controlled for open state. `met-leaderkey` already consumes a Ratcore model and remains a separate family adapter.

`iced-widgets::menu::IcedMenuAdapter` and `iced-widgets::dialog::IcedDialogAdapter` each own one accepted model, normalize Iced input into the shared messages, and draw only the shared projection. Open state stays caller-controlled. `MenuModel::policy` and `DialogInteractionModel::policy` expose the accepted policy read-only, so the dialog adapter draws a close button only when the policy lets it dismiss without keeping a second copy. Neither adapter positions the overlay, blocks the interface behind a modal dialog, detects the outside press that becomes `Backdrop`, or executes `FocusRequest` and `FocusReturn`; those stay with the application's overlay layer. Shift+Tab is the only modified key either adapter accepts, because a dialog traps focus.

## Authority boundary

Menu and dialog catalogs contain no closures, payloads, renderer nodes, geometry, focus handles, clocks, executors, I/O, persistence, or authorization.

An application must resolve the current payload and attach current identity, capability, and authorization after an activation intent. Equal labels or strings do not merge identity or authority domains.

## Verification

- 14 focused Ratcore menu/dialog tests cover nested, disabled, stale, activation, dismissal, focus-return, empty, semantic, and accepted-policy cases.
- The `iced-widgets` menu and dialog tests apply the shared reducer both ways, press the center and edges of every enabled, disabled, and separator cell through a real Iced interface loop, and compare rendered pixel regions. Manual mutation testing killed 35 of 35 menu mutants and 32 of 32 dialog mutants.
- The full Ratcore test suite passes.
- Focused `rat-chrome` and Meteorite context-menu adapter tests pass.
- `met-overlay`, `met-leaderkey`, and the Subwayrat showcase compile.
- Strict `rat-chrome` Clippy and source-focused Ratcore Clippy evidence pass.
- Downstream-authority, dependency, formatting, and Cairn gates pass.
- Ratcore source imports no renderer, DOM, callback, payload, executor, or I/O type.
