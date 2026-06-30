## Phase 1: Baseline

- [x] [serial] r[subwayrat_web_renderer.full_mouse_input_adapters] Run baseline `./tools/check-workspace.sh ratcore` before core adapter changes.
- [x] [serial] r[subwayrat_web_renderer.validation_profile] Run baseline `./tools/check-workspace.sh subwayrat-web` before web-shell changes.

## Phase 2: Modifier extraction

- [x] [serial] r[subwayrat_web_renderer.full_mouse_input_adapters] Wire Ratzilla mouse `ctrl`, `alt`, and `shift` fields into shared pointer modifiers at the web shell boundary.
- [x] [parallel] r[subwayrat_web_renderer.full_mouse_input_adapters.scenario] Add positive tests proving Ratzilla modifier metadata reaches normalized pointer events and web input outcomes.
- [x] [parallel] r[subwayrat_web_renderer.full_mouse_input_adapters.unsupported] Add negative evidence that Ratzilla 0.3.1 does not expose mouse `meta`, keeping that backend limitation explicit.
- [x] [serial] r[subwayrat_web_renderer.mouse_smoke_evidence] Extend browser interaction smoke so a modifier-bearing pointer event is asserted through the live Ratzilla grid.

## Phase 3: Evidence and validation

- [x] [serial] r[renderer_parity_matrix.full_mouse_support_matrix] Update renderer parity, desktop capability, pointer-routing, and Subwayrat web evidence docs/specs with the modifier result and remaining meta limitation.
- [x] [serial] [depends:verification] Run post-change `./tools/check-workspace.sh ratcore`, `./tools/check-workspace.sh subwayrat-web`, and focused lifecycle structure checks for this change.
