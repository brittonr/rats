## Why

The accepted Meteorite/Ratzilla embedding contract describes a real embedded terminal surface, but the checked `met-showcase` implementation currently evaluates and displays a pure mount descriptor only. `RatzillaEmbeddingDemo` renders cards containing accepted host/fixture/backend facts; it does not create the declared host element or invoke a WASM mount API. Existing tests therefore prove descriptor, catalog, and parity boundaries, not mounted embedding.

A follow-up must close this gap without relabeling the embedded Ratatui surface as native Dioxus component parity. Meteorite owns the host and Dioxus lifecycle; `rat-ratzilla` owns terminal creation, rendering, terminal-cell input, and cleanup inside that host.

## What Changes

- Expose a target-gated `rat-ratzilla` mount API accepting the validated descriptor/plan and targeting a caller-owned host element by stable ID.
- Add an actual Meteorite host element and Dioxus effect/lifecycle bridge that mounts after the node exists and unmounts exactly once on component removal or remount.
- Render one maintained functional Ratzilla fixture inside `met-showcase`, then support fixture switching only through current validated catalog plans.
- Keep surrounding Meteorite controls, focus handoff, mount status, diagnostics, evidence, and native-DOM parity labels separate from terminal-cell input.
- Add a linked combined Dioxus/Ratzilla bundle and mounted Chromium evidence for host creation, nested Ratzilla grid, input ownership, resize, fixture render, remount, and cleanup.

## Out of Scope

- Converting Ratatui widgets into Dioxus components or using embedding evidence to complete native Meteorite DOM parity.
- Letting Meteorite duplicate terminal hit testing, mutate Subwayrat state through unrelated Dioxus callbacks, or own Ratzilla backend/render-loop resources.
- Putting DOM nodes, Dioxus signals, Ratzilla terminals, event closures, mount registries, or browser handles into Ratcore.
- Supporting Canvas/WebGL, multiple simultaneous production surfaces, cross-browser behavior, or downstream application embedding without separate evidence.

## Impact

- **Files**: `rat-ratzilla` library/WASM mount modules, target-gated `met-showcase` dependency and Dioxus component lifecycle, combined web bundle configuration, browser harness scenarios, embedding/parity docs, and accepted requirement corrections.
- **Compatibility**: pure descriptors remain the preflight contract; an accepted plan does not become a runtime success until host lookup and mount complete.
- **Testing**: pure preflight regressions, actual host mount/remount/unmount, fixture/input/resize behavior, missing/detached/duplicate host failures, listener cleanup, and exact combined bundle receipts.
