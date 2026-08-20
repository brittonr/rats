## Why

Meteorite can show Subwayrat components in a browser today only if the renderer boundary stays explicit. Subwayrat widgets are Ratatui components, while Meteorite components are Dioxus components. Ratzilla can render Ratatui into a browser-owned DOM, canvas, or WebGL surface, but that does not make the widgets part of Meteorite's Dioxus virtual DOM.

This change explores the supported interop shape: Meteorite owns the page, layout, theming shell, and host element; Ratzilla owns an embedded terminal surface that renders selected Subwayrat fixtures through the existing `rat-ratzilla` and `ratcore` web-renderer contracts. The goal is to prove whether this is useful and maintainable without hiding renderer divergence or duplicating fixture data.

## What Changes

- Define the embedded Ratzilla surface as an interop boundary, not a Dioxus component conversion path.
- Specify a mount contract for a Meteorite-owned host element, selected Subwayrat fixture or widget ID, backend choice, lifecycle events, and deterministic diagnostics.
- Reuse shared browser showcase and fixture catalog data where possible so embedded Subwayrat content keeps stable fixture IDs, labels, support status, and evidence.
- Keep keyboard and mouse input inside the Ratzilla surface routed through existing `ratcore` adapters instead of Meteorite reinterpreting terminal-cell events.
- Add parity matrix rows that distinguish “Meteorite embeds a Ratzilla terminal surface” from “Meteorite has native DOM component parity.”
- Plan positive and negative evidence for wasm checks, mount descriptors, missing-host failures, duplicate mounts, unsupported fixtures, and browser smoke coverage.

## Impact

- **Files**: new or expanded `rat-ratzilla` embeddable shell API, optional `met-showcase` exploratory section, `ratcore` mount-descriptor or catalog helpers if shared logic is needed, renderer parity docs, browser smoke fixtures, and this Cairn delta.
- **Testing**: positive mount descriptor and browser-render checks; negative diagnostics for missing host, zero-sized host, duplicate mount, unsupported fixture, missing backend, and unavailable browser tooling; focused `rat-ratzilla`, `met-showcase`, `ratcore`, and Cairn validation gates when available.
