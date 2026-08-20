## Phase 1: Inventory and baseline

- [ ] [serial] r[theme_tokens.contrast_inventory] Inventory RGB text, muted-text, focus, status, background, and surface role pairs.
- [ ] [parallel] r[theme_tokens.contrast_inventory.scenario] Record each pair's use, floor, renderer scope, evidence meaning, and unknown palette cases.
- [ ] [serial] r[theme_tokens.contrast_boundary] Record the pinned `ratcn` theme reference, MIT terms, copied regions, rejected fixed-VGA behavior, and notice result.
- [ ] [parallel] r[theme_tokens.contrast_compatibility.scenario] Run the planned floors against current presets and record all failures before token edits.

## Phase 2: Contrast model

- [ ] [serial] r[theme_tokens.contrast_model] Add deterministic `#RRGGBB` parsing, sRGB linearization, relative luminance, and ratio calculation.
- [ ] [parallel] r[theme_tokens.contrast_model.scenario] Test valid, malformed, exact-threshold, near-threshold, black, white, and equal-color vectors.
- [ ] [serial] r[theme_tokens.contrast_floors] Apply 4.5:1 text floors, 3:1 focus and status floors, and unequal background and surface rules.
- [ ] [parallel] r[theme_tokens.contrast_floors.scenario] Add one negative fixture below each floor and make sure that diagnostics name both roles and ratios.
- [ ] [serial] r[theme_tokens.contrast_unknown_palette] Add explicit unverified results for ANSI, indexed, reset, forced-platform, and unknown host colors.
- [ ] [parallel] r[theme_tokens.contrast_unknown_palette.scenario] Prove that no fixed RGB substitution can turn an unknown palette into passing evidence.

## Phase 3: Generation and compatibility

- [ ] [serial] r[theme_tokens.contrast_gate] Run contrast validation before generated Rust or CSS artifact acceptance.
- [ ] [parallel] r[theme_tokens.contrast_gate.scenario] Prove a schema-valid contrast failure leaves accepted generated files byte-identical.
- [ ] [serial] r[theme_tokens.contrast_compatibility] If a current preset fails, change the smallest token set and record old ratios, visible impact, outputs, and hashes.
- [ ] [parallel] r[theme_tokens.contrast_boundary.scenario] Document numeric evidence limits for terminals, fonts, forced colors, screen readers, and certification.

## Phase 4: Verification

- [ ] [parallel] r[theme_tokens.contrast_verification.scenario] Run positive and negative preset fixtures, including malformed, unknown-palette, preservation, and threshold cases.
- [ ] [parallel] r[theme_tokens.contrast_verification] Run Nickel export, Ratcore theme tests, freshness, previews, compatibility, format, Clippy, and Cairn checks.
