## Why

Meteorite has a real Dioxus web showcase and a supported browser-WASM portability cell, but those facts currently refer to different evidence surfaces. `./tools/check-workspace.sh met-showcase` runs package tests without building or mounting the showcase in a browser. The maintained `meteorite-web` browser runtime receipt mounts a focused accessibility fixture containing `met-core`/`met-widgets`, not the full `met-showcase` application. The browser showcase catalog therefore correctly remains partial and names the missing root browser-smoke profile.

A full showcase runtime rail is needed before the portal can claim that the checked application bundle mounts and representative Meteorite components interact in a browser. It must remain separate from accessibility-tree, semantic, screenshot, and reusable-library compile evidence.

## What Changes

- Add a repository-owned Meteorite showcase web profile that typechecks, links/builds with `dx build --platform web`, validates the bundle, serves it from a bounded loopback harness, and mounts it in an exact named browser.
- Add stable readiness and interaction markers to the showcase without exposing test-only authority to ordinary component state.
- Exercise representative native DOM behavior: initial render, theme change, dialog open/close, tabs or selection, keyboard activation, pointer activation, and one negative disabled/invalid path.
- Reject unexpected console/runtime output, timeouts, missing assets, stale markers, and unavailable browser/build tooling.
- Publish a distinct `meteorite-showcase-web` compile/browser-runtime profile and update the browser portal from partial only after its required evidence passes.

## Out of Scope

- Replacing the focused Chromium accessibility-tree rail or treating DOM interaction as screen-reader evidence.
- Claiming every Meteorite component, browser engine, OS, viewport, mobile keyboard, visual pixel, physical focus path, or downstream application.
- Adding browser automation clients, process handles, DOM events, or Dioxus runtime handles to Ratcore or reusable component APIs.
- Making heavy browser execution part of every cheap package check unless the maintained aggregate explicitly adopts that cost.

## Impact

- **Files**: `met-showcase` readiness/interaction hooks and assets, a standalone or repository tool browser harness, `tools/check-workspace.sh`, portability profile generation/CI, browser catalog/portal facts, generated receipts, and web runtime documentation.
- **Evidence**: separate typecheck, bundle, mount, interaction, console, failure, and cleanup receipts with exact browser/runner identities.
- **Testing**: harness self-tests, missing-tool and stale-marker negatives, repeated mounted runs, representative component interactions, package/native regression tests, and Cairn gates.
