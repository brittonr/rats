## Design

### Integration model

Meteorite embeds Subwayrat through a renderer-owned terminal viewport. A Dioxus component may create and style a host element, but Ratzilla creates the Ratatui terminal backend, render loop, event handlers, and terminal-cell DOM/canvas/WebGL artifact inside that host. The embedded surface must be labeled as Subwayrat/Ratzilla content so users and parity evidence do not confuse it with native Meteorite DOM parity.

### Mount contract

The exploratory contract should be data-first:

- stable host element ID supplied by Meteorite;
- selected shared fixture ID or Subwayrat widget ID;
- backend choice such as DOM first, with Canvas/WebGL as later options;
- initial size and resize policy;
- focus and input policy;
- lifecycle commands for mount, redraw, resize, and unmount;
- deterministic diagnostics for rejected or degraded states.

If the contract grows beyond shell glue, the pure descriptor and validation logic should live in `ratcore` or a pure `rat-ratzilla` module. Browser DOM lookup, `Terminal` creation, callbacks, and frame scheduling stay in the wasm shell.

### Renderer and input boundaries

Ratzilla owns terminal-cell input. Meteorite may focus the host, frame it, and expose surrounding controls, but Ratzilla key and mouse events should normalize through the existing `ratcore::subwayrat_web_renderer` and pointer-routing adapters. Meteorite must not duplicate terminal hit-testing or reinterpret Ratzilla cell events as Dioxus events unless a future shared action contract explicitly allows it.

### Shared catalog use

The embedded surface should select content from the existing shared fixture/browser showcase catalog where possible. That keeps fixture IDs, labels, renderer support, unsupported reasons, launch context, and evidence text stable across `rat-ratzilla`, `rat-showcase`, and `met-showcase`.

### Failure behavior

The embedded shell must fail closed. Missing host elements, duplicate host IDs, zero-sized hosts, unmounted Dioxus nodes, unavailable wasm backend, unsupported fixtures, missing browser tooling, and adapter failures return deterministic diagnostics. They must not panic, silently mutate unrelated Meteorite state, or mark native Meteorite parity complete.

### Validation strategy

Start with pure validation of the mount descriptor and catalog selection. Then prove a small wasm/browser slice can mount into a known host and render one selected fixture. Browser evidence should name the backend, host ID, fixture ID, rendered labels, and limitations. Negative tests should cover malformed descriptors and unavailable runtime prerequisites before any showcase row is marked complete.
