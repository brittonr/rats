# Layered key-sequence resolution

This document records implementation and compatibility evidence for `r[action_registry.key_sequence_*]`. The accepted core resolves bounded logical key sequences to `ActionId`; contextual action routing still chooses a handler, and application shells still execute typed messages/effects.

## GNU Emacs source-adoption record

The behavior review is pinned to GNU Emacs tag `emacs-30.1`, annotated tag object `9127d0a55bfc3c742d1b631b33271f957c89ea27`, peeled source commit `8ac894e2246f25d2a2a97d866b10e6e0b0fede5a`. Reviewed documentation/source families were `doc/lispref/keymaps.texi`, command/key-sequence sections under `doc/lispref/`, `lisp/subr.el` transient-map behavior, and user-facing describe-key/where-is behavior under the Emacs help sources.

GNU Emacs program source is GPL-3.0-or-later; applicable manuals carry GNU Free Documentation License notices in their source. Rats independently implements only these published concepts:

| Concept reviewed | Rats adaptation | Coupling rejected |
| --- | --- | --- |
| key sequences and prefix maps | bounded non-empty `KeySequence`, explicit pending continuations, exact/prefix validation | Emacs character encodings, Lisp strings/vectors, command symbols, prefix arguments, recursive editing |
| ordered active keymaps | explicit generated `ActiveBindingLayers`, numeric precedence, deterministic shadow evidence | dynamic variables, buffer mutation, global mutable maps, insertion-order choice |
| transient maps | explicit generation-bound transient/modal layers | hidden timers, recursive command loops, callbacks |
| self-documentation | production-backed describe-sequence, where-is, continuations, winner/shadow/source/capability projections | help-buffer rendering and Emacs key notation |

No Emacs source, test, table, default binding, or documentation phrasing was copied. There are therefore no vendored GPL/GFDL regions or notices to add. Any future copied material must identify exact regions, receive an explicit license decision, and preserve applicable notices before landing.

## Pre-change compatibility and dispatch inventory

| Path | Pre-change authority | Risk/classification | Current action |
| --- | --- | --- | --- |
| `ActionDescriptor::shortcut`, registry assembly, `action/surfaces.rs` | one optional shortcut per descriptor; registry blocks equal one-chord conflicts | duplicate metadata/binding authority and one-shortcut projections | `binding_catalog_from_registry_defaults` is an explicit one-stroke migration input. Descriptor projections remain compatibility-only and are not shared layered-resolution evidence. |
| `action/keybinding_editor.rs` | one default/override `ActionShortcut` per action | assign/clear/reset cannot represent multiple sequences or prefix conflicts | retained compatibility API; new `SequenceCapture` and atomic `BindingEditCommand` APIs are authoritative for layered catalogs. |
| `action/desktop_menu.rs`, `surface/commands.rs` | local accelerator/label reconstruction | display can diverge from resolver precedence | new consumers use describe/where-is projections; old local accelerators remain a visible migration gap. |
| `rat-keymap::Map` | `HashMap<Mode, HashMap<Chord, Action>>` and Crossterm one-chord resolution | renderer-specific authority and previous hash-order help output | follow-up migration completed: storage/resolution now uses `LogicalKeystroke`, help is deterministic, and multi-stroke input explicitly hands off to the layered resolver. It remains component-local, not application dispatch evidence. |
| Rat tree/showcase keymaps | widget/showcase-local `rat-keymap` modes | can select local widget actions without shared `ActionId` routing | explicit compatibility gap pending widget-by-widget adoption. |
| Ratcore/Subwayrat/Meteorite leader-key | character/submenu state machine | a menu interaction model, not a general active-layer resolver | Subwayrat now consumes `MenuInput` or logical strokes and Meteorite converts at its widget edge; feature-specific leader behavior remains independent and does not replace the shared resolver. |
| Meteorite command palette/menu shortcut strings | display-only `Option<String>` or local accelerator labels | assumes one preformatted shortcut | where-is/describe outputs provide multiple neutral labels and capability reasons; component display migration remains explicit. |
| replay leader/menu adapters | fixture-specific character selection | could reimplement winner selection | new layered replay calls the production reducer and contextual router. Old leader fixture remains scoped to leader-menu behavior. |
| contextual routing/application runtime | generation-bound `ActionId` invocation and typed shell message | direct key callback could bypass route checks | `dispatch_resolved_binding` and workspace `dispatch_workspace_contextual_key_sequence` always revalidate routing generation before a shell message; no binding stores a callback. |
| Subwayrat/Meteorite physical input | Crossterm or Dioxus/DOM-local facts | backend events/modifiers/composition differ | `rat-keymap::normalize_event` and `met_widgets::normalize_meteorite_key` convert local facts; the Iced adapter converts actual key facts through `normalize_renderer_key_input` and is partial for the reasons recorded in the parity matrix. |

The authoritative layered model is one accepted `BindingCatalogSnapshot`. Legacy descriptor shortcuts, `rat-keymap::Map`, leader-menu characters, and display strings are not silently counted as migrated shared resolution.

## Pure logical model and catalog

`ratcore::action_registry` now provides nominal `ActionBindingId` and `BindingLayerId` values; validated `LogicalKey`, `KeyModifier`, `LogicalKeystroke`, and bounded non-empty `KeySequence` values; explicit source/default/user-replacement provenance; and zero-to-many bindings per action.

Default limits are eight strokes, 4,096 bindings, 32 declared layers, 16 active layers, and 64 immediate continuations, each under a hard maximum. Validation is atomic and deterministic. It rejects zero/non-monotonic generations, malformed or duplicate IDs, unknown action/layer references, unsupported/composition keys, duplicate modifiers, malformed replacement provenance, reserved sequences, equal-precedence duplicate/exact-prefix conflicts, excessive collections, and continuation fan-out. A rejected candidate returns the exact previous snapshot.

`ActionBinding` contains data only: action, sequence, layer, source/replacement provenance, and enablement. It cannot hold a renderer event, callback, handler, focus handle, timer, executor, or application state.

## Layer activation and deterministic resolution

Applications activate explicit layer identities with observed lifecycle generations and one accepted context/focus generation. Activation rejects unknown, duplicate, disabled, stale, or excessive layers and sorts by descending precedence plus stable identity for evidence. Stable identity never breaks semantic ambiguity.

For each sequence, the highest active precedence with an eligible exact or prefix match controls the result. A higher focused/transient/modal prefix shadows lower exact bindings. An active modal layer blocks lower fallback even when it has no matching command. Catalog validation prevents ordinary equal-precedence duplicate/exact-prefix ambiguity; the resolver still fails closed defensively if ambiguous accepted data is encountered.

Outcomes are resolved action/binding provenance, pending continuations, unbound, blocked, ambiguous, or stale. Provenance records active layers and winner, pending, shadowed, disabled, inactive, modal-blocked, or ambiguous decisions. Resolution does not choose a handler.

## Pending reducer and explicit expiry

`KeySequenceState` stores only a pending logical sequence and its catalog/context generations. `reduce_key_sequence` consumes explicit stroke, cancel, expire, reset, accepted-snapshot replacement, or unsupported-key inputs. It reads no clock.

A context/catalog replacement clears an old prefix with a stale outcome. Generation-bound stale strokes/expiry cannot complete it. Unsupported physical input preserves current accepted state and reports a renderer diagnostic. Resolved, unbound, blocked, ambiguous, cancelled, and expired outcomes clear pending state. A shell may schedule a timeout and later submit `Expire`; waiting remains outside Ratcore.

## Introspection and editing

`describe_key_sequence` delegates to the production resolver. `where_is_action` projects every binding for an action. `project_binding_command_views` supplies multiple-binding rows to keymap, leader, menu, palette, and shortcut-help adapters from that same accepted state. These projections preserve complete sequence/source/layer identity, winner/shadow/disabled/inactive/ambiguous reasons, and renderer capability support.

`SequenceCapture` accumulates a complete sequence against observed generations. Add, replace, clear, clear-action, reset-action, and unsupported-capture commands rebuild and validate a complete candidate catalog. Replacement retains the disabled default and names it in user-override provenance; reset removes user overrides and restores non-user bindings. Reserved, stale, excessive, duplicate, and prefix-conflicting edits preserve the previous catalog without committing partial strokes. Existing one-chord editor APIs remain documented compatibility shells.

## Renderer and dispatch boundaries

The shared `RendererKeyInput` adapter is plain data. Subwayrat maps Crossterm press events locally, rejects release/repeat policy, and reports unavailable Meta/Super/Hyper facts rather than inventing them. Meteorite maps Dioxus/DOM-extracted key, modifier, composition, repeat, and location facts locally; location never enters logical equality. The Iced adapter maps actual key/location/modifier facts through this profile, while composition, repeat, and unsupported modifiers remain explicit gaps and its parity cell stays partial.

A `ResolvedActionBinding` is generation-bound and contains `ActionId` plus catalog/layer/source provenance. `dispatch_resolved_binding` rejects stale catalog/context data and then creates a production `ActionInvocation` with `ActionActivationSurface::Keybinding`. Contextual routing distinguishes bound-but-disabled/unhandled from unbound key input. Workspace adaptation emits a typed runtime message only for an accepted route. No callback is stored or invoked by Ratcore.

## Replay and tests

Layered replay accepts logical reducer inputs, carries renderer provenance, and delegates every stroke to `reduce_key_sequence`. Only a production resolved outcome is passed to `dispatch_resolved_binding`; replay contains no alternate layer, binding, or handler selector.

Focused tests cover:

- empty/excessive sequences, duplicate/unsupported modifiers, unsupported/function/composition keys, canonical order;
- duplicate/unknown/reserved/malformed override catalogs, exact-prefix conflicts, limits, and previous-snapshot preservation;
- focused override, application fallback, higher prefix shadowing, transient override, modal block, insertion-order independence;
- pending continuation, resolve, cancel, explicit expiry, unbound, stale stroke, snapshot replacement, and unsupported-state preservation;
- describe/where-is parity and unsupported renderer capability evidence;
- complete capture, add/replace/clear/reset, stale edit, unsupported capture, and atomic prefix-conflict rejection;
- Subwayrat and Meteorite normalization plus local repeat/composition rejection;
- production contextual replay, bound-but-unhandled versus unbound, and stale binding dispatch.

## Purity and remaining gaps

Ratcore key-sequence files contain no Crossterm, Ratatui, Dioxus, DOM, Iced event, Emacs runtime/source, keyboard-layout, callback, closure field, timer/clock read, terminal/window handle, executor, filesystem, process, network, or environment dependency. They use bounded in-memory values only.

Remaining compatibility paths are intentionally visible: legacy descriptor shortcut projections, component-local one-stroke maps, feature-specific leader-menu character dispatch, desktop-menu accelerators, preformatted palette/help strings, showcase-local direct mappings, and the Iced key adapter, which normalizes key facts but selects no bindings of its own. The keymap/tree/leader paths are now backend-neutral but are still not claimed as migrated application-level layered resolution. Follow-up adoption should replace each application decision owner with the accepted catalog/reducer rather than add another resolver.

The completed backend extraction, adapter capability matrix, and source migration are documented in `docs/backend-neutral-input.md`.

## Verification

Commands used for this slice:

```text
./subwayrat/.cargo-check.sh test -p ratcore
./subwayrat/.cargo-check.sh test -p rat-keymap
./subwayrat/.cargo-check.sh test -p met-widgets
./subwayrat/.cargo-check.sh metadata --no-deps --format-version 1
./tools/check-workspace.sh ratcore metadata hygiene quality
cairn gate proposal add-layered-key-sequence-resolution --root . --policy cairn-policy/generated/cairn-policy.json
cairn gate design add-layered-key-sequence-resolution --root . --policy cairn-policy/generated/cairn-policy.json
cairn gate tasks add-layered-key-sequence-resolution --root . --policy cairn-policy/generated/cairn-policy.json
cairn validate --root . --strict
```

Ratcore and `rat-keymap` focused tests pass. The full `met-widgets` run executes the new adapter test successfully but retains an unrelated existing failure in `workspace_shell::tests::diagnostics_and_disabled_actions_remain_visible`; the new key-sequence test passes in that run. The root Octet gate remains blocked by the unbaselined finding queue, including strict import/naming/assertion findings surfaced in the new slice alongside existing workspace debt. No stable ID was added and no lint was weakened merely for closeout; focused Rust compiler/package evidence remains fail-closed and the quality blocker stays visible.
