# Ratzilla browser input and lifecycle

## Scope

This evidence is bounded to `rat-ratzilla` 0.3.1's DOM backend, exact `wasm32-unknown-unknown`, and Chromium 149.0.7827.53 in the `subwayrat-web` profile. It strengthens the three functional Ratzilla fixtures; it does not establish universal browser input or whole-Subwayrat parity.

Runtime hit testing no longer uses an `80×24` authorization constant. The shell accepts finite host pixels, backend grid dimensions, derived cell dimensions, device scale, attachment state, and a monotonically increasing measurement generation. A route is accepted only after the same generation is marked as the visible frame. Zero, detached, non-finite, overflowing, stale, frame-mismatched, and out-of-grid facts fail without changing widget or capture state.

## Ownership

One owner is named per physical event class:

- Ratzilla owns ordinary key and mouse normalization and supplies measured cell coordinates.
- A capture-phase DOM key owner handles only facts Ratzilla 0.3.1 drops: repeat and Meta. It stops propagation before Ratzilla receives those cases.
- The DOM edge owns wheel, focus, composition, bounded touch, and pointer lifecycle facts that Ratzilla does not expose. Raw events are copied immediately into finite Rust values and never enter Ratcore or reusable widget state.
- Window resize invalidates shell measurement. The next frame asks the backend for current grid dimensions, accepts a new generation, and publishes a post-redraw marker.

The exact capability matrix is `docs/generated/ratzilla-browser-input/capabilities.tsv`. `complete` requires mounted-direct evidence. Drag/capture, Meta pointer, touch, and composition remain partial where synthetic or event-level evidence is weaker than trusted capture, a physical touch device, or real IME correctness. Physical key location remains unsupported because Ratzilla drops it.

## Lifecycle

A single WASM mount owns terminal/backend state, Ratzilla callbacks, 17 bounded DOM listeners, the resize registration, redraw callback, host association, and active capture. Cleanup requested by the shell lifecycle event is scheduled outside the currently executing listener; owner-handle cleanup may run synchronously while a retired-handle guard protects any pending animation callback. It drops the terminal and its Ratzilla listeners, removes every direct listener, stops scheduling redraw, clears capture, and records one content-free lifecycle marker. Repeated cleanup is inert. Browser evidence dispatches wheel and Meta input after cleanup and rejects any post-unmount mutation marker.

The pure lifecycle model additionally covers partial mount, detached host, zero listeners, observer registration failure, backend failure, active capture cleanup, idempotent unmount, post-unmount callbacks, and mount-after-complete-cleanup.

## Evidence

`./tools/check-workspace.sh subwayrat-web` runs:

- 36 native `rat-ratzilla` tests for registry, knowledge fixtures, geometry, capability, extended input, duplicate events, drag/capture, touch, composition, repeat, and lifecycle models;
- strict all-target no-dependency Clippy;
- exact WASM typecheck and link plus a real Trunk bundle;
- the render, Enter, Escape, measured primary pointer, and all four functional fixture scenarios, including `knowledge.workflow`;
- mounted `geometry-resize`, `wheel`, `drag`, `drag-cancel`, `focus`, `meta`, `touch-unavailable`, `composition`, `repeat`, `remount`, and `lifecycle` scenarios;
- a mounted missing-redraw expected failure, malformed harness tests, missing browser/bundler failures, and checked source/browser/capability receipt validation.

Mounted routes require shell-written accepted-state or diagnostic DOM markers, not merely event dispatch. Geometry resize requires generation 2 accepted after an initial generation 1 frame. Wheel, focus, Meta key, composition, and repeat have one-route/one-diagnostic markers. Drag observes start/update/commit count 3 and start/cancel count 2. The pure lifecycle negative proves active capture cleanup reaches `capture=none`. Drag stays partial because the maintained dump-DOM runner synthesizes pointer events. Touch intentionally observes the unavailable zero-touch-list diagnostic and stays partial. Remount requires old cleanup before one new mounted surface. Lifecycle requires `cleanup=1:listeners=0:redraw=0:capture=none` and no later input marker.

## Non-claims

Passing does not prove:

- Firefox, Safari, another Chromium build, another Ratzilla backend, or another target;
- arbitrary keyboard layouts, dead-key semantics, physical key location, global shortcuts, or accessibility input delivery;
- complete IME correctness or native composition UI;
- trusted pointer capture, all drag gestures, Meta-modified pointer suppression, or pixel geometry parity;
- physical touch/pen devices, multi-touch gestures, pressure, tilt, or every compatibility-mouse policy;
- horizontal/high-resolution wheel semantics or every OS scroll preference;
- screen-reader behavior, visual correctness, downstream application support, security, release readiness, PTYs, processes, networking, or terminal emulation.
