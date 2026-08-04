## Why

The Ratzilla shell links, bundles, mounts, and displays shared browser fixture metadata, but its normal selected-fixture path calls `render_shared_fixture_context` rather than rendering the fixture's Subwayrat widget implementation. The spinner, progress, and status widget functions are fallback paths used only when catalog rows are absent. Enter, Escape, and pointer smoke currently prove shared action labels but do not change fixture selection or exercise a fixture reducer.

The existing bounded web-renderer claim should grow from catalog/navigation evidence into functional widget evidence before more crates or embedded consumers rely on it. Fixture identity and state remain shared where already accepted, while Ratatui rendering stays in `rat-ratzilla` or the owning Subwayrat widget crate.

## What Changes

- Define a checked Ratzilla fixture renderer registry that maps supported shared fixture IDs to real Subwayrat render/state adapters.
- Implement actual browser rendering for the existing `dialog.basic`, `chrome.shell`, and `theme.tokens` catalog rows, with `knowledge.workflow` or additional widgets admitted only after their dependencies and interactions pass the same gate.
- Add selection/navigation state and typed local messages so keyboard and pointer actions produce visible accepted state transitions rather than status labels only.
- Keep catalog context, evidence, unsupported reasons, and launch help visible beside or around the rendered fixture.
- Add native `TestBackend` and mounted browser evidence for each supported fixture, including malformed fixture/state and disabled-action negatives.

## Out of Scope

- Moving Ratatui rendering, `Frame`, buffers, Ratzilla types, browser handles, or component lifecycle into Ratcore.
- Building a universal component IR, translating Subwayrat widgets into Dioxus components, or claiming pixel-identical terminal/browser output.
- Rendering every Subwayrat crate in one change or hiding widgets that require native terminal/process effects.
- Treating fixture labels, catalog membership, semantic hashes, or screenshots as proof that the widget itself rendered and interacted.

## Impact

- **Files**: `rat-ratzilla` model/reducer/registry/render modules, selected widget adapters, browser catalog support rows, browser smoke scenarios, native renderer tests, parity/evidence docs, and the Subwayrat web-renderer spec.
- **Compatibility**: existing fixture IDs and catalog facts remain stable; evidence status becomes stricter because a supported functional row requires real render and transition proof.
- **Testing**: registry validation, per-fixture native buffer assertions, mounted browser render/interaction facts, rejected state/action cases, unsupported fixture diagnostics, and focused WASM/native/Cairn gates.
