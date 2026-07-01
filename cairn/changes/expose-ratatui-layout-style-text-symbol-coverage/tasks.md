## Phase 1: Primitive inventory

- [ ] [serial] r[ratatui_integration.primitive_coverage] Inventory Ratatui layout, style, text, and symbol primitive families and decide which are pass-through, showcased, shared-helper candidates, unsupported, or needs-evidence.
- [ ] [parallel] r[ratatui_integration.primitive_coverage.scenario] Add positive rows or examples for flexible layout, spacing, row/column/position iteration, masked text, style shorthands, color/palette decisions, and symbol families.
- [ ] [parallel] r[ratatui_integration.primitive_coverage.validation] Add negative rows or checks for zero-sized areas, impossible geometry, invalid colors, empty/masked text, and missing symbols.

## Phase 2: Examples and helpers

- [ ] [serial] r[ratatui_integration.primitive_coverage] Add showcase/docs coverage for selected primitives and extract pure helpers only when multiple widget families need the behavior.
- [ ] [parallel] r[ratatui_integration.primitive_coverage.scenario] Verify examples produce deterministic layout/style/text/symbol output.
- [ ] [parallel] r[ratatui_integration.primitive_coverage.validation] Verify edge cases degrade through no-op, fallback, clamp, or diagnostic behavior.

## Phase 3: Validation

- [ ] [serial] [depends:verification] Run focused helper tests if code is added, `rat-showcase` checks if examples change, docs updates, local Cairn structure checks, and Cairn validation/gates when the CLI is available.
