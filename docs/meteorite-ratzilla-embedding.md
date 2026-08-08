# Meteorite Ratzilla embedding evidence

## Scope and boundary

Meteorite hosts one Subwayrat surface as an embedded Ratzilla DOM terminal. Meteorite owns the Dioxus page, stable host ID, layout, framing, page controls, mount generation, and component cleanup. `rat-ratzilla` owns terminal construction, Ratatui rendering, measured cell geometry, terminal input, listeners, redraw, capture state, and active mount registration inside that host.

This is not native Dioxus component reuse. The host carries `data-meteorite-native-dom-parity="partial"`, and the harness fails if embedded evidence relabels it complete.

## Preflight versus runtime

`ratcore::subwayrat_web_renderer` still evaluates a plain `EmbeddedRatzillaMountDescriptor`: host ID, fixture ID, `dom` backend, initial dimensions, and lifecycle/input policies. Its accepted plan is preflight only.

The renderer-owned runtime separately reports preflight accepted, mounting, mounted, rejected, failed, unmounting, and unmounted states bound to a `MountGeneration`. Native tests preserve an existing mount atomically when a replacement is stale, duplicate, or preflight-rejected. Runtime host validation rejects missing/detached/zero-sized hosts, unsupported backends/fixtures, and backend initialization failure without publishing mounted success.

## Real mount boundary

On `wasm32` only, `rat_ratzilla::web_mount::mount_by_id`:

1. consumes an accepted current plan and generation;
2. finds the caller-owned `meteorite-ratzilla-host` element and verifies attachment/nonzero geometry;
3. rejects an active duplicate `host::backend` key;
4. constructs `DomBackend::new_by_id`, yielding one nested `meteorite-ratzilla-host_ratzilla_grid`;
5. selects the plan's private functional fixture implementation;
6. returns one `EmbeddedMountHandle` that owns the Ratzilla resources.

The dependency is target-gated in `met-showcase`; Ratcore and reusable Meteorite/Subwayrat widget crates receive no Dioxus signals, DOM nodes, terminals, event closures, or mount registry.

## Dioxus lifecycle

`RatzillaEmbeddingDemo` renders the namespaced host first. A Dioxus effect observes only the mount generation and invokes the imperative boundary after commit. Ordinary rerenders do not create another grid. The surrounding controls send bounded fixture-selection, remount, or unmount requests; they do not calculate terminal cells or mutate widget state directly.

Fixture selection calls the current handle with a catalog-supported fixture ID. Explicit remount cleans the old terminal before creating generation 2. `use_drop` and the explicit unmount control invoke idempotent cleanup. Cleanup drops terminal/backend state and Ratzilla callbacks, removes all direct listeners, stops redraw, clears capture, removes the active key, empties only the caller-owned host, and records `data-ratzilla-cleanup="complete"`. A retired-handle guard keeps a pending animation callback alive until it can observe cleanup, preventing after-drop callback execution.

## Direct evidence

`./tools/check-workspace.sh meteorite-ratzilla-embedding` builds the combined production Dioxus/Ratzilla WASM bundle and runs each exact-Chromium scenario twice:

- `embedded-render`: Dioxus host, exactly one nested grid, mounted runtime, and real `chrome.shell` content;
- `embedded-input`: Enter reaches the Ratzilla reducer and redraws `Chrome command accepted`;
- `embedded-resize`: host resize reaches measurement generation 2/frame 2;
- `embedded-fixture`: a Meteorite control sends a validated request and the grid redraws the real `dialog.basic` implementation;
- `embedded-remount`: generation 2 is mounted with exactly one grid and no dropped-closure runtime error;
- `embedded-cleanup`: host is empty, runtime is unmounted, cleanup is complete, and late key/wheel dispatch cannot add an input marker.

The nine-row checked scenario matrix is `docs/generated/meteorite-ratzilla-embedding/scenarios.tsv`; the content-free exact-browser/source receipt is `docs/generated/meteorite-ratzilla-embedding/receipt.json`. Harness negatives reject descriptor-only cards, missing or duplicate nested grids, catalog labels without implementation content, leaked post-unmount input, native-DOM parity relabeling, missing bundle/browser, browser console/runtime errors, nondeterministic normalized markers, and cleanup failure.

Pure/native evidence additionally covers stale generations, duplicate runtime mount, missing/detached/zero host facts, unsupported fixture/backend, backend failure, partial mount, active capture cleanup, repeated cleanup, callback rejection, and mount-after-cleanup.

## Bounded claim

Passing is limited to `met-showcase`, Dioxus web crates 0.7.10 with `dx 0.7.9`, `rat-ratzilla` DOM 0.3.1, exact `wasm32-unknown-unknown`, and Chromium 149.0.7827.53. It does not prove:

- native Dioxus component parity or accessibility-tree/screen-reader parity;
- Canvas/WebGL backends, multiple simultaneous production surfaces, or whole-Subwayrat parity;
- another browser, browser version, target, operating system, device, or physical input path;
- pixel/visual parity, complete IME/touch/drag behavior, security, release readiness, or performance;
- downstream application integration, authority, persistence, PTYs, processes, networking, or terminal emulation.
