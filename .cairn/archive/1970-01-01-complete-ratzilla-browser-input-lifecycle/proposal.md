## Why

The current Ratzilla shell normalizes the keyboard and mouse fields exposed by Ratzilla 0.3.1, but its runtime boundary still assumes fixed `80×24` grid bounds and lacks maintained browser proof for resize-derived geometry, wheel, drag/capture, touch, composition/text input, and mouse Meta. The parity matrix correctly leaves wheel, drag, and Meta selection partial.

Supporting more browser behavior should not guess missing facts in Ratcore or mark Ratzilla complete based on pure fallback tests. The shell may use stable backend APIs or narrowly collect DOM facts that Ratzilla omits, but it needs one event owner, measured coordinates, deterministic capability diagnostics, and finite listener/render-loop cleanup.

## What Changes

- Replace fixed pointer bounds with generation-bound measurements derived from the mounted backend/host and update them through a bounded resize path.
- Define a shell capability snapshot for keyboard, pointer, wheel, drag/capture, touch, composition/text, modifier, focus, and lifecycle facts.
- Normalize stable Ratzilla events first; where required facts are unavailable, add narrowly scoped target-gated DOM listeners in `rat-ratzilla` without duplicating dispatch.
- Add wheel, drag start/update/commit/cancel, pointer capture/loss, Meta, touch, focus, resize, composition, and repeat handling where directly supportable; keep unavailable paths typed and partial.
- Add mount/redraw/resize/focus/unmount lifecycle ownership and browser smoke scenarios proving listener cleanup and state convergence.

## Out of Scope

- Claiming universal keyboard layouts, complete IME correctness, all touch/pen gestures, every browser engine, global shortcuts, accessibility input delivery, or pixel geometry parity.
- Putting DOM/Ratzilla events, `ResizeObserver`, listeners, browser globals, render loops, or focus handles into Ratcore or reusable widget state.
- Synthesizing unsupported fields, routing one physical event through both Ratzilla and DOM adapters, or using target labels as capabilities.
- Adding local PTY, process, network transport, or terminal-emulator behavior.

## Impact

- **Files**: `rat-ratzilla` WASM shell modules and target dependencies, Ratcore plain input/capability facts if needed, Ratzilla browser harness scenarios, pointer/input parity rows, lifecycle docs, and web-renderer evidence.
- **Dependencies**: `web-sys` features are admitted only at the Ratzilla backend edge if Ratzilla cannot expose required stable facts.
- **Testing**: measured geometry/resize, wheel/drag/touch/composition/focus cases, duplicate-event prevention, stale measurement/capture negatives, mount/unmount leak checks, and exact mounted browser receipts.
