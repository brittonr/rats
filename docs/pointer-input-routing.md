# Pointer input routing evidence

This document records the shared pointer event taxonomy and current renderer-boundary inventory for full mouse support work.

## Shared taxonomy

`ratcore::pointer_input_routing` now accepts immutable, renderer-neutral `PointerEvent` values with:

- coordinate space: viewport, widget-local, document, screen, or terminal-cell;
- coordinates: integer logical point;
- phase: down, move, enter, leave, wheel, up, drag start/update/commit/cancel;
- button and active button-state: primary, secondary, middle, back, forward, none, plus explicit unsupported diagnostics;
- wheel delta: horizontal/vertical delta with line, page, pixel, or cell units;
- click count: none, single, double, higher count, or unsupported diagnostic;
- source: mouse, touch, pen, terminal, Ratzilla, DOM, or unsupported diagnostic;
- modifiers: ctrl, alt, shift, meta;
- optional captured target for pure drag/capture routing.

Successful routes include an interaction class (`Activation`, `ContextMenu`, `WheelScroll`, `Hover`, `DragStart`, `DragUpdate`, `DragCommit`, `DragCancel`, `PassThrough`, `ModalCapture`, or `NoOpDiagnostic`) and capture lifecycle metadata (`Start`, `Update`, `Release`, `Cancel`, `Modal`, or `None`). Unsupported source, button, active-button state, phase, coordinate space, wheel unit, or click metadata fails closed with `PointerDiagnosticCode::UnsupportedKind` before application intent is emitted.

## Renderer-boundary inventory

| Boundary | Current local or unsupported event handling | Shared taxonomy target | Evidence / next action |
| --- | --- | --- | --- |
| Ratcore pointer core | Previously carried only position, button, phase, source, modifiers, and optional capture target. | Complete event metadata, deterministic diagnostics, capture lifecycle, and route action classification. | `ratcore/src/pointer/routing.rs`; `./tools/check-workspace.sh ratcore`. |
| Subwayrat terminal shell | Showcase shell historically handled left-button down and vertical scroll while other crossterm mouse paths stayed shell-local or ignored. | Normalize down, up, drag, move, scroll, buttons, modifiers, coordinates, and unsupported terminal variants into shared events. | Implemented as pure `SubwayratMouseInput` / `normalize_subwayrat_mouse_input` adapter with positive drag/scroll and negative unsupported-kind tests. |
| Ratzilla web shell | Existing adapter maps button down/up/click/double-click and reported moved/entered/exited/unidentified paths through the shared router; ctrl/alt/shift mouse modifiers are now extracted from Ratzilla 0.3.1 events, while mouse meta-key state is not exposed by that backend. | Normalize movement, enter, exit, supported buttons, single-click, double-click, coordinates, button-state, and every exposed modifier into shared outcomes, with unavailable modifier fields named as backend limitations. | Implemented as `RatzillaPointerInput` / `normalize_ratzilla_mouse_input`; the `rat-ratzilla` shell maps moved/entered/exited as buttonless shared events and passes ctrl/alt/shift modifiers through browser smoke-visible pointer outcomes. |
| Meteorite DOM components | Component-local Dioxus handlers own click, hover, context menu, selection, and overlay close behavior. | Extract DOM pointer/mouse/wheel/context-menu fields into renderer-owned helpers that pass shared events to ratcore without storing DOM event objects. | Implemented as pure `DomPointerInput` / `normalize_dom_pointer_input` helpers for click, context menu, hover/move, wheel, drag, cancel, and unsupported paths. |
| Experimental Iced native pilot | Iced owns floating logical positions, window scale/size, native events, button/modifier state, subscriptions, and capture lifetime. | Convert logical or physical coordinates through a checked scale policy, infer bounded drag phases, and route through shared hit maps without storing native events in Ratcore. | Implemented in `iced-showcase::input` for keyboard/text, mouse/touch, wheel, drag/capture, modifiers, resize/focus/close/redraw, invalid scale/coordinates, unsupported buttons/phases, disabled regions, and stale capture; experimental only. |
| Docking drag/resize | Shared docking drag sessions exist, but renderer mouse outcomes must consistently feed session reducers. | Convert shared pointer drag route outcomes into docking drag/resize start, update, preview, commit, and cancel intents. | Implemented as `ratcore::docking::pointer_outcome_to_session_event` with positive drag-start and negative non-drag/diagnostic tests. |

## Scene-intent evaluation boundary

The private fixture described in `docs/scene-intent-evaluation.md` demonstrates that one accepted transform/clip/layer projection can derive ordered hit rectangles. It does not define another pointer router: normalized events, capture, pass-through/modal policy, stale-target checks, and application routing remain here. The scene evaluation is deferred and exports no Ratcore API; its hit records are semantic feasibility evidence rather than renderer runtime proof.

## Validation evidence

- Baseline before taxonomy edits: `./tools/check-workspace.sh ratcore` passed.
- Post-change focused check: `./tools/check-workspace.sh ratcore` passed after adding positive and negative pointer taxonomy, capture lifecycle, unsupported-detail, and route-classification tests.
- Adapter slice focused check: `./tools/check-workspace.sh ratcore` passed after adding pure Subwayrat terminal, Ratzilla, DOM, renderer-hit-map, and docking pointer bridge tests.
- Full mouse proof check: `./tools/check-workspace.sh ratcore` passed after adding `PointerMouseReplayTarget` positive/negative fixtures, DOM/TUI route artifacts, full mouse matrix validation, Ratzilla fallback smoke sequences, modifier propagation tests, and missing-drag/stale-capture diagnostics.
- Iced adapter check: `./tools/check-workspace.sh iced-showcase` passes actual `iced::Event` conversion, logical/physical coordinate, wheel, drag/capture, modifier, resize/focus/close, invalid geometry, unsupported event, disabled target, and stale target tests; native event and window lifetime remain package-owned.
- Ratzilla modifier extraction check: `./tools/check-workspace.sh subwayrat-web` passed with browser pointer smoke asserting `modifiers=Ctrl+Alt+Shift`; mouse `meta` remains unavailable in Ratzilla 0.3.1 and is tracked in `docs/renderer-parity-matrix.md`.
