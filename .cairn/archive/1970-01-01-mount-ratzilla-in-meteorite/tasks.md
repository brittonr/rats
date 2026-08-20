## Phase 1: Runtime contract correction

- [x] [serial] r[meteorite_ratzilla_embedding.runtime_outcome] Separate pure preflight acceptance from mounting/mounted/failed/unmounted runtime states and generation-bound diagnostics.
- [x] [parallel] r[meteorite_ratzilla_embedding.runtime_outcome.scenario] Test accepted-preflight-with-missing-host, stale generation, duplicate runtime mount, backend failure, and atomic prior-mount preservation.
- [x] [serial] r[meteorite_ratzilla_embedding.runtime_mount] Expose a WASM-only `rat-ratzilla` mount API targeting a caller-owned host ID and returning a lifecycle owner or typed failure.
- [x] [parallel] r[meteorite_ratzilla_embedding.runtime_mount.scenario] Prove one accepted host creates one nested Ratzilla terminal with the selected functional fixture and no Crossterm/process dependency.

## Phase 2: Dioxus host lifecycle

- [x] [serial] r[meteorite_ratzilla_embedding.dioxus_host] Render the actual namespaced host in `met-showcase` and mount it from a post-commit Dioxus effect with target-gated dependencies.
- [x] [parallel] r[meteorite_ratzilla_embedding.dioxus_host.scenario] Test rerender, fixture change, host focus/framing, component remount, and no duplicate terminal creation.
- [x] [serial] r[meteorite_ratzilla_embedding.runtime_cleanup] Connect effect cleanup to idempotent Ratzilla unmount, observer/listener/redraw/capture release, and mount-key removal.
- [x] [parallel] r[meteorite_ratzilla_embedding.runtime_cleanup.scenario] Test partial mount, detached host, active capture, repeated cleanup, stale callback, and post-unmount input with no state mutation.

## Phase 3: Combined browser evidence

- [x] [serial] r[meteorite_ratzilla_embedding.runtime_evidence] Extend the Meteorite web harness to observe Dioxus host plus nested grid, real fixture content, terminal input, resize, remount, and cleanup.
- [x] [parallel] r[meteorite_ratzilla_embedding.runtime_evidence.scenario] Reject descriptor-only cards, missing nested grid, catalog labels without fixture render, duplicate grids, leaked callbacks, and native-DOM parity relabeling.
- [x] [serial] r[meteorite_ratzilla_embedding.runtime_verification] Update embedding/parity/catalog docs and exact receipts; run combined link/bundle/browser, pure/native regressions, dependency boundaries, and Cairn gates plus strict validation.
