# Contextual action routing

This document records implementation evidence for `r[action_registry.context_*]`. The accepted slice adds pure contextual routing to Ratcore and pilots it in the shared workspace shell. It does not add a callback registry, authorization system, plugin runtime, or renderer executor. Layered logical key input now resolves separately to `ActionId` before entering this boundary; catalog/prefix provenance and compatibility gaps are recorded in `docs/layered-key-sequence-resolution.md`.

## Source adoption record

The Rats resolver is independently authored. No Qt, GPUI, or Zed source, test, table, or documentation text was copied. The source licenses below are provenance records, not vendored notices. Any future copy must identify exact regions and preserve the applicable notices.

| Source | Immutable identity and license | Concepts reviewed/adapted | Coupling rejected |
| --- | --- | --- | --- |
| Qt `qtbase` 6.8.3 | commit `c07c2d5a527a644d36e7853d55132ae38921682f`; `src/gui/kernel/qaction.{h,cpp}` and `qshortcutmap.cpp`; `LicenseRef-Qt-Commercial OR LGPL-3.0-only OR GPL-2.0-only OR GPL-3.0-only`; copyright headers retained upstream | Stable action metadata shared by menus/toolbars/shortcuts, enablement reflected on every surface, explicit shortcut contexts, deterministic ambiguity handling | `QObject`, signals/slots, widget/window pointers, Qt shortcut/event types, GUI-thread state, callbacks, and application lifetime |
| Zed / GPUI 0.194.3 | commit `5df1775990dee09114a1423317561c34699f67ac`; `crates/gpui/src/key_dispatch.rs` and dispatch/focus structures; repository `LICENSE-APACHE` and `LICENSE-AGPL` (GPUI Apache-2.0 notice points to the repository Apache license; Zed application sources are AGPL-3.0) | Typed actions, key-context/focus chains, nearest focused action listener, contextual keymaps, workspace-level fallback | GPUI entities, `Window`, `Context`, `FocusHandle`, listeners/closures, tasks, effects, render lifecycle, globals, and Zed application services |

The independently developed Rats design uses immutable records, nominal IDs, a bounded enum AST, deterministic validation, and route receipts. It does not translate either framework algorithm line-for-line.

## Pre-change enablement and dispatch inventory

| Surface/path | Pre-change decision owner | Baseline gap | Contextual pilot action |
| --- | --- | --- | --- |
| Ratcore action keymap and leader projections | `ActionDescriptor::enablement` plus shortcut-conflict blocking | No focused owner or modal policy; active keymap entries could not name an invocation target | `project_contextual_action_surfaces` retains only actions with accepted production route probes. |
| Menu, toolbar, shortcut help, command palette projections | Action registry snapshot | All surfaces shared static enablement, but not context ownership or generation | Contextual projections overlay one accepted route/diagnostic onto every surface. |
| Shared command palette reducer and Meteorite callback | Candidate disabled state, followed by `EventHandler<ActionId>` | Selection had stable action identity but callback consumers could choose a handler independently | The workspace adapter receives `ActionInvocation`, re-resolves, then emits a typed workspace message. Dioxus callback execution remains shell-owned. |
| Meteorite workspace action button | `WorkspaceShellActionProjection::enabled`, then `WorkspaceShellIntent::InvokeAction` | Static enabled state; no route generation or target provenance | The pilot surfaces and `dispatch_workspace_contextual_action` are the accepted route-aware input seam. Existing non-pilot callers remain compatibility paths, not contextual-parity evidence. |
| Subwayrat terminal-IDE key/palette/pointer mapping | Showcase-local action-to-interaction matches | Key and pointer paths could select local interactions directly; focus state could become stale between display and activation | Multi-surface workspace replay normalizes Subwayrat activations into the same generation-bound invocation seam. Existing showcase-only matches remain outside the bounded workspace pilot. |
| Accessibility semantic actions | Semantic tree validates node/action generation and emits `ActionId` | Correct semantic target generation, but contextual owner selection was a later application concern | `ActionActivationSurface::Semantic` invokes the same contextual resolver; semantic generation and routing generation remain distinct checks. |
| Pointer router | Shared hit map returns action identity | Hit testing was shared, handler ownership was not | `ActionActivationSurface::Pointer` carries hit-selected identity into production contextual invocation. |
| Application callbacks/effects | Owning Subwayrat/Meteorite shell | Appropriate effect ownership, but possible direct callback bypass | Accepted routes map to `WorkspaceContextualActionMessage`; Ratcore never stores or calls a handler. Direct callback paths are excluded from the contextual pilot claim. |

No implicit action bubbling contract existed before this change. Static descriptor enablement could agree across visible surfaces while dispatch remained app-local, and old `InvokeAction(ActionId)` values contained no observed generation. Those compatibility paths remain visible above rather than being counted as migrated contextual evidence.

## Pure model and validation

`ratcore::action_registry` now exposes:

- nominal `ActionContextId`, `ActionHandlerRegistrationId`, and `ActionContextFactId` types;
- immutable contexts with parent/order, semantic kind, lifecycle generation, active/visible/enabled state, disabled reason, modal boundary, optional focus scope/node association, and typed facts;
- registrations with one existing `ActionId`, owner and observed owner generation, bounded predicate, `i16` priority, `Stop`/`Bubble`/`RootOnly`/`FocusedChain` propagation, enablement, and explicit modal escape;
- atomic candidate acceptance that preserves the previous snapshot on duplicate identities, missing parents, cycles, invalid roots/chains, stale generations/focus links, contradictory modals, malformed/unknown/wrong-kind facts, unknown actions/owners, invalid root-only propagation, or malformed predicates;
- a bounded predicate vocabulary: `Always`, `All`, `Any`, `Not`, typed fact presence/equality, context kind, focused/ancestor, and action enabled/disabled state. Default limits are depth 8 and 64 nodes, with hard safety maxima. No code/string evaluator variant exists.

Validation sorts diagnostics by code, action, context, registration, field, and message. Equal text in distinct ID namespaces remains compiler-distinct. Invalid candidates return the prior accepted snapshot unchanged.

## Resolution, probes, and stale behavior

A route probe validates the focused-to-root chain and action metadata, then inspects registrations nearest-context first. Same-context priority is descending. Stable registration ID orders evidence only: equal winning priorities return `Ambiguous` and do not pick by insertion or ID order.

- `Stop` prevents fallback when a local registration is ineligible or disabled.
- `Bubble` and `FocusedChain` permit ancestor search when no local registration accepts.
- `RootOnly` is valid only on the application root.
- An active modal blocks outer owners unless the boundary or registration explicitly allows escape.
- Disabled action metadata, owners, or registrations return `Disabled`; modal/stopping policy returns `Blocked`; predicate mismatch returns `Unsupported`; no registration returns `Unhandled`.

Probes contain action, routing generation, active chain, every considered registration and decision, and the accepted registration/context/owner generation when present. Invocation compares the surface-observed generation with the current snapshot before probing. A mismatch returns `StaleRouteGeneration` and no route, so an enabled item rendered before focus, modal, registration, or enablement changes cannot hit the previous pane.

## Workspace pilot and typed runtime boundary

`build_workspace_contextual_action_pilot` derives application, active workspace, focused pane, editor/tree content, and optional modal contexts from `WorkspaceShellModel` plus explicit generation/options. It registers representative close-pane, find, select-all, refresh, open-palette, and dismiss actions.

The pilot covers:

- content find overriding application find;
- disabled content bubbling to application find;
- workspace refresh overriding application refresh and falling back when disabled;
- pane close and select-all stopping when disabled/inapplicable;
- modal blocking, explicit command-palette escape, and modal dismiss;
- editor/tree context facts, stale generation, and malformed workspace focus;
- menu, palette, toolbar, shortcut-help, keybinding, pointer, and semantic activation through one production resolver.

`dispatch_workspace_contextual_action` turns only an accepted route into a typed `WorkspaceContextualActionMessage` carrying application/workspace/pane/content/modal target identity. `dispatch_workspace_contextual_key_sequence` first verifies accepted binding/catalog/context generations, then uses the same production invocation and message mapping; a binding never embeds a handler. The application may then update state or request effects through its typed runtime. Filesystem, process, network, terminal, window, task, and authorization checks remain at the application effect boundary. UI applicability is not authorization.

## Replay and renderer evidence

`replay_action_routes` calls production invocation for each normalized step and records full receipts. `replay_workspace_contextual_actions` additionally records the typed runtime-message identity. Tests compare Subwayrat and Meteorite menu/key/pointer/semantic steps and the bounded Iced adapter marker where applicable; they compare routes, diagnostics, generations, and runtime messages, not renderer callbacks or pixels. The separate Iced pilot now mounts a bounded workspace replay/update path experimentally; it does not change maintained contextual parity or prove callbacks, authorization, or pixels.

Negative replay/tests reject stale generations, malformed chains, disabled owners, modal crossing, equal-priority ambiguity, and unhandled actions. Replay cannot hold a callback and has no alternate target-selection implementation.

## Framework and dependency boundary

The contextual Ratcore modules contain no `ratatui`, Crossterm, Dioxus, Iced, Qt, GPUI/Zed, DOM, terminal, window, task, executor, callback, closure field, filesystem, process, network, environment, or clock dependency. Inputs are plain action/context/focus/registration/request values; outputs are snapshots, projections, routes, typed messages, or diagnostics. Predicate evaluation and route probing execute no application behavior.

## Verification

Focused evidence commands:

```text
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh metadata
./tools/check-workspace.sh hygiene
./tools/check-workspace.sh quality
rg -n "ratatui|crossterm|dioxus|iced|QObject|gpui|Window|Task|Executor|std::fs|std::process|std::net|Instant|SystemTime" ratcore/src/action/contextual* ratcore/src/workspace_shell/parts/routing.rs
cairn gate proposal add-contextual-action-routing --root .
cairn gate design add-contextual-action-routing --root .
cairn gate tasks add-contextual-action-routing --root .
cairn validate --root . --strict
```

Ratcore formatting and all 338 focused unit tests plus 13 doc/compile-fail tests pass, including graph, predicate, precedence, modal, ambiguity, surface agreement, stale invocation, workspace message, and replay cases. The final Octet inventory reports no finding in any changed contextual-routing source. The official root quality gate still fails closed on 173 unbaselined stable IDs in untouched workspace files; no lint was weakened and no baseline entry was added merely to close this change.
