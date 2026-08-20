## Phase 1: Boundary and contract

- [x] [serial] r[meteorite_ratzilla_embedding.boundary] Confirm and document that the supported shape is an embedded Ratzilla terminal surface inside Meteorite, not direct Dioxus component reuse.
- [x] [serial] r[meteorite_ratzilla_embedding.host_contract] Define the data-first mount descriptor for host ID, fixture/widget ID, backend choice, size policy, focus/input policy, lifecycle, and diagnostics.
- [x] [parallel] r[meteorite_ratzilla_embedding.host_contract.scenario] Add positive pure tests for valid mount descriptors and selected shared fixture/widget IDs.
- [x] [parallel] r[meteorite_ratzilla_embedding.lifecycle_failure.scenario] Add negative pure tests for missing host ID, empty fixture/widget ID, unsupported backend, zero-sized host, duplicate mount key, and unsupported fixture.

## Phase 2: Ratzilla embeddable shell

- [x] [serial] r[meteorite_ratzilla_embedding.host_contract] Expose a wasm-only `rat-ratzilla` mount shell that can target a caller-owned DOM element, starting with the Ratzilla DOM backend.
- [x] [parallel] r[meteorite_ratzilla_embedding.input_boundary] Route embedded surface keyboard and mouse events through existing `ratcore` Ratzilla adapters and preserve unsupported-event diagnostics.
- [x] [parallel] r[meteorite_ratzilla_embedding.lifecycle_failure] Implement safe mount, resize/redraw, and unmount behavior without leaking render loops or event handlers across Dioxus remounts.
- [x] [parallel] r[meteorite_ratzilla_embedding.lifecycle_failure.scenario] Add negative shell tests or smoke fixtures for missing host, duplicate mount, unmounted host, unavailable backend, and unsupported fixture diagnostics.

## Phase 3: Meteorite exploration surface

- [x] [serial] r[meteorite_ratzilla_embedding.boundary.scenario] Add an experimental `met-showcase` surface or route that creates a Meteorite-owned host element and labels the embedded content as Subwayrat/Ratzilla.
- [x] [parallel] r[meteorite_ratzilla_embedding.shared_catalog] Select embedded content from shared fixture/browser showcase catalog data instead of duplicating fixture definitions.
- [x] [parallel] r[meteorite_ratzilla_embedding.shared_catalog.scenario] Show stable fixture ID, label, renderer support, evidence text, and unsupported reasons around the embedded surface.
- [x] [parallel] r[meteorite_ratzilla_embedding.input_boundary.scenario] Prove host focus and surrounding Meteorite controls do not reinterpret terminal-cell input or mutate Subwayrat state outside shared outcomes.

## Phase 4: Parity and evidence

- [x] [serial] r[renderer_parity_matrix.embedded_ratzilla_surface_rows] Add parity rows that distinguish embedded Subwayrat/Ratzilla surface support from native Meteorite DOM component parity.
- [x] [parallel] r[renderer_parity_matrix.embedded_ratzilla_surface_rows.validation] Add negative validation for rows that mark Meteorite DOM parity complete using only embedded Ratzilla evidence.
- [x] [parallel] r[meteorite_ratzilla_embedding.evidence] Record focused evidence for wasm typecheck, linked bundle or browser smoke, host mount, selected fixture ID, backend, rendered labels, diagnostics, and limitations.
- [x] [serial] r[meteorite_ratzilla_embedding.evidence.scenario] Run focused `ratcore`, `rat-ratzilla`, `met-showcase`, and browser-smoke checks for the implemented slice.
- [x] [serial] [depends:cairn-validation] Run Cairn validation/gates when the CLI is available, or record local structure and requirement-ID checks as fallback evidence.
