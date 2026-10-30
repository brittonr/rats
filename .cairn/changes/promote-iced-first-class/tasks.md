## Phase 1: Library split and dependency record

- [x] [serial] r[iced_native_renderer.widgets_package] Add `iced/crates/iced-widgets`, move the theme and input modules from `iced-showcase` by clean cutover with every caller, script, inventory row, and doc path updated and no re-export, and rename the host-portability owner to `iced-maintainers`.
- [x] [parallel] r[iced_native_renderer.widgets_package.scenario] Prove an external consumer builds and drives an Iced element for a shared family using only `iced-widgets` and Ratcore, with no showcase, evidence file, or window.
- [x] [serial] r[iced_native_renderer.support_window] Keep the exact Iced pin, enable only the audited feature set, extend the dependency-boundary rail to both Iced packages and the exact pin and feature list, and record the update procedure.
- [x] [parallel] r[iced_native_renderer.support_window.scenario] Add negative boundary cases for a floating requirement, an unaudited feature, and an Iced manifest outside the Iced packages.
- [ ] [serial] r[iced_native_renderer.dependency_audit] Update the dependency audit for the added features, the direct `iced_runtime` and `png` dependencies, the Wayland stack, the font, and the support window.
- [ ] [parallel] r[iced_native_renderer.dependency_audit.scenario] Record each enabled feature's need and the duplicate transitive generations in `docs/iced-native-renderer.md`.

## Phase 2: Capture, adapters, and accessibility

- [ ] [serial] r[iced_native_renderer.visual_capture] Add offscreen capture with the embedded font and exact-target binding, deterministic PNG artifacts, the `iced-visual` adapter, and snapshot manifest entries for the supported fixtures.
- [ ] [parallel] r[iced_native_renderer.visual_capture.scenario] Test determinism across repeated renders and rejection of drifted bytes, size, font, renderer, version, target, and relabeled semantic bytes.
- [ ] [serial] r[iced_native_renderer.component_adapters] Add the tabs, date picker, time input, tree, listbox, menu, and dialog adapters delegating to the shared reducers and projections, with headless inventory rows graded by evidence.
- [ ] [parallel] r[iced_native_renderer.component_adapters.scenario] Reproduce the checked tabs adapter receipt byte for byte and test malformed, stale, hidden, and disabled input for every adapter.
- [ ] [serial] r[iced_native_renderer.accessibility_ownership] Add the Iced semantic projection with explicit limitation and document ownership, the unsupported native status, and the revisit trigger.
- [ ] [parallel] r[iced_native_renderer.accessibility_ownership.scenario] Test valid and invalid snapshots and reject classification of the projection as native accessibility evidence.

## Phase 3: Maintained promotion

- [ ] [serial] r[iced_native_renderer.maintained_lifecycle] Promote the family, target, and evidence adapters to Maintained, replace the experimental pilot scopes with `iced.target` and `iced.evidence`, add Iced to the default parity and fixture scopes and the visual scope, rename the pilot identifiers, and rewrite the exclusion tests.
- [ ] [parallel] r[iced_native_renderer.maintained_lifecycle.scenario] Test missing, unevidenced, unreasoned, and unplanned Iced cells and prove the Subwayrat and Meteorite output is unchanged.
- [ ] [serial] r[iced_native_renderer.fixture_slice] Give every built-in fixture and parity row an honest Iced cell, support `dialog.basic`, and keep every unsupported fixture visible with a reason and next action.
- [ ] [parallel] r[iced_native_renderer.fixture_slice.scenario] Verify supported rows have visual evidence and every other row has a reason and next action.
- [ ] [serial] r[iced_native_renderer.input_adapters] Keep the input adapter in `iced-widgets` and cover the event classes the adapters require.
- [ ] [parallel] r[iced_native_renderer.input_adapters.scenario] Keep the invalid-geometry, scale, button, phase, and stale-target negatives passing after the move.
- [ ] [serial] r[iced_native_renderer.pilot_shell] Keep `iced-showcase` as the shell and binary for the maintained target and update its description and window title.
- [ ] [parallel] r[iced_native_renderer.pilot_shell.scenario] Verify the existing Subwayrat, Ratzilla, and Meteorite launch and dependency behavior is unchanged.
- [ ] [serial] r[iced_native_renderer.native_smoke] Keep the bounded X11 smoke, add a Wayland smoke with a headless compositor, and wire the per-OS smoke for Windows and macOS CI.
- [ ] [parallel] r[iced_native_renderer.native_smoke.scenario] Verify a missing display, backend failure, early close, and missing frame each fail with a named stage.
- [ ] [serial] r[iced_native_renderer.platform_matrix] Add the maintained `native-iced` host-portability profile, run direct Linux grades, wire Windows and macOS jobs, and publish the per-path matrix with missing cells visible.
- [ ] [parallel] r[iced_native_renderer.platform_matrix.scenario] Verify Linux receipts leave Windows and macOS missing and a Wayland cell separate from X11.
- [ ] [serial] r[iced_native_renderer.boundary] Update the boundary rail and inventory so Iced terminates in `iced-widgets` and `iced-showcase` only.
- [ ] [parallel] r[iced_native_renderer.boundary.scenario] Verify Ratcore, Subwayrat, and Meteorite dependency trees and sources stay free of Iced.

## Phase 4: Closeout

- [ ] [serial] r[iced_native_renderer.promotion_gate] Replace the defer decision in `docs/iced-native-renderer.md` with the promotion record: owner, accepted budget, evidence per condition, and owned revisit triggers.
- [ ] [parallel] r[iced_native_renderer.promotion_gate.scenario] Verify every missing or unsupported condition lists an owner, reason, and revisit trigger.
- [ ] [serial] r[iced_native_renderer.verification] Add the Iced profiles to `./tools/check-workspace.sh all`, update validation docs and README, run the focused rails, and pass the Cairn gates.
- [ ] [parallel] r[iced_native_renderer.verification.scenario] Verify the closeout evidence separates roles and makes no native-accessibility, unproven-platform, or adapterless-family claim.
