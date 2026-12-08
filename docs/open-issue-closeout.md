# Open issue closeout audit

Audit date: 2026-12-07. Repository: `brittonr/rats`. Audited main:
`aba521256cda303e353c09ff706ca096b8862fa5` (`fix(rats-verify): finish host
portability inventory for new packages`).

This is a static source/test/doc audit. No GitHub issue was closed, commented
on, labelled, or edited. No test suite was executed for this document; the
evidence below names the implementing commits, files, tests, receipts, and
checked rails that exist at `aba5212`.

## Scope and counts

At the original audit (`aba5212`), GitHub reported **43 open issues**: #5, #6,
#7, #10 through #49. Issues #8 and #9 were already closed.

**Current snapshot (Wave 12 re-audit, main `23e2217`).** GitHub reports **22
open issues**: #5, #13, #14, #16–#26, #28, #31–#36, #40. Status: **0
close-ready**, **21 keep-open with reachable evidence work**, **1 keep-open
with a downstream Kiln gate**, **0 blocked on an external artifact**. The
tables below record the original `aba5212` audit and the `f485d85`/Wave 6
addenda; the Wave 12 addendum at the end supersedes their status counts, gap
statements, and the shared-blocker list.

| Status (at `aba5212`) | Count | Meaning |
| --- | ---: | --- |
| Close-ready | 9 | Every acceptance item has checked code/test/doc evidence at `aba5212`; close with the cited evidence. |
| Keep-open | 19 | Some acceptance items remain and are reachable in this checkout. Each row names the exact gap. |
| Blocked | 15 | The implementation or evaluation is done, but remaining evidence needs a named external artifact or pinned tool. |

## Shared external blockers

These recur below; they are recorded once here rather than repeated in full.

1. **Pinned Chromium mismatch.** Maintained browser evidence pins
   `Chrome/149.0.7827.53` (`docs/performance-evidence.md`,
   `docs/browser-accessibility-runtime.md`). This host exposes
   `157.0.8103.38`; 155/157 receipts cannot stand in for the pinned engine.
   `docs/showcase-edge-coverage.md` additionally records that the maintained
   accessibility fixture does not mount the new rich components.
2. **`libghostty-vt` unavailable.** The intended backend is
   `libghostty-vt = "0.2.2"` (crates.io; default build vendors libghostty and
   needs Zig). No such crate is pinned or vendored in this workspace, and the
   local Nix store supplies only the 0.1.0 C shared library. The reference
   interpreter `rats-reference-vt-oracle-v1` runs instead;
   `ghostty_vt_oracle()` fails closed. See
   `docs/terminal-image-content-boundary.md`.
3. **Relax not runnable.** No `relax` binary or release artifact is available,
   and the pinned 579 MB source build was not provisioned. The recorded
   decision is `no-go`; `docs/generated/relax-evaluation/decision.txt`.
4. **Graphics Lab evidence absent.** `OnixResearch/graphics-lab` #1-#3 were
   open with no linked report at the inspected revision. `#15`'s qualification
   matrix therefore records `defer`.

## Close-ready

| Issue | Landed evidence | Close rationale |
| --- | --- | --- |
| #6 `a11y(tooltip)` | `4bbdbaf` implements the local APG tooltip state machine in `meteorite/crates/met-overlay/src/tooltip.rs`: `role="tooltip"`, trigger `aria-describedby`, Escape dismissal with focus retained, and a hover bridge. Tests: `the_trigger_is_described_by_the_tooltip_and_keeps_its_name`, `the_content_publishes_the_tooltip_role_only_while_open`, `hover_moves_from_the_trigger_to_the_tooltip_without_closing`, `leaving_the_whole_tooltip_region_closes_except_when_focus_remains`, `escape_dismisses_until_the_trigger_is_entered_again`. Contract documented in `docs/meteorite-overlay-semantics.md`. | All accepted behaviors are covered by focused tests; `rat-chrome` painter controls already carry their own labels. |
| #11 terminal coalescing/buffering | `4615f76`. `rat-starter/src/terminal.rs` wraps stdout in a 64 KiB `BufWriter` and drains queued events with a 16 ms / 64-event budget; `rat-showcase/src/terminal/{input.rs,terminal.rs}` batches queued input without postponing the absolute `FRAME_INTERVAL` deadline. Tests: `pending_event_batch_stops_at_event_and_time_budgets`, `idle_source_does_not_block_the_batch`, `queued_events_produce_one_draw_not_one_per_event`, `queued_input_is_batched_and_does_not_postpone_the_frame_deadline`; cleanup tests `partial_setup_failure_restores_acquired_capabilities` and `cleanup_continues_and_primary_error_stays_first`. | Coalescing, one draw per batch, timer cadence, backend buffering, and cleanup acceptance are all represented. |
| #15 gpucanvas qualification | `93f371a`. `docs/gpucanvas-adapter-evaluation.md` names the six-story cohort, the MIT source revision `338a88dd`, and the decision input isolation. `docs/generated/gpucanvas-qualification/decision.txt` records `decision=defer`, `default_renderer=dom`, `adapter_dependency=none`, and the three open Graphics Lab prerequisites. `qualification.tsv` records each cell; `tools/check-gpucanvas-qualification.sh` refuses an adopt decision while required evidence is missing and rejects a gpucanvas/React/GPU dependency. | The issue is an evaluation and explicitly permits a defer outcome. Defer is recorded with the missing upstream evidence named, and no adapter or dependency was adopted. |
| #38 deterministic splat fixtures | `9aa7639`. `splat-core/src/fixture.rs` provides `tiny_gaussians`, `tiny_triangles`, `pixel_art_grid`, `gaussian_cloud`, `soft_triangle_cloud`, and `triangle_mesh`, all seeded and clock/RNG/file free. `export.rs` writes PLY, SPLAT, SPZ and OFF. Tests: `seeded_fixtures_are_deterministic`, `fixture_exports_are_byte_identical_across_runs`, PLY/SPLAT/SPZ/OFF round trips, and `malformed_inputs_return_typed_errors`; goldens are checked under `splat-core/tests/goldens`. | Generated scenes and all requested formats are exercised at test time without committed third-party captures. |
| #39 colour capability / `NO_COLOR` | `6c0c2f0`. `subwayrat/crates/rat-widgets/src/theme/capability.rs` exposes `ColorCapabilitySnapshot::from_terminal_facts(no_color, colorterm, term)`, truecolor/256/16/none degradation, per-role contrast evidence, and non-colour cues. Tests: `no_color_and_terminal_facts_select_the_effective_tier`, `truecolor_preserves_rgb_and_degrades_through_known_palettes`, `no_color_projection_keeps_non_colour_cues`, `low_contrast_measured_roles_are_reported_not_silently_accepted`. `rat-starter` observes the environment once and prints the effective tier; `no_color_status_keeps_non_colour_cues_visible`. Policy recorded in `docs/theme-contrast-validation.md` and `docs/accessibility-semantics.md`. | Capability is caller input, 16-colour contrast stays explicitly `Unverified`, and focus/error/selection keep text cues. |
| #42 typst compiler adapter | `b82d96c`. `rat-typst/Cargo.toml` keeps `default = []` and gates `typst`, `typst-layout`, `typst-kit` and `typst-render` at `=0.15.1`. `src/compile.rs` compiles in process and returns typed diagnostics; package roots are rejected and `#read`/`#image` are confined to the caller root. Tests: `compiles_fixture_and_rasterizes_png`, `raster_and_fixed_date_are_reproducible`, `bad_document_returns_typed_diagnostics`, `file_access_is_rooted_and_packages_fail_closed`, `image_access_outside_the_root_fails_closed`, `root_confinement_rejects_existing_escape_targets`, and the no-feature test `export_api_works_without_the_compiler_feature`. `README.md` in the crate records the NOTICE review, the 243,887,488-byte debug preview binary versus 6,744,888-byte export binary, and the four inventory effects. | Default-off dependency isolation, in-process compile, typed failure, fail-closed file/package policy, size/licence record, and inventory rows are all present. |
| #44 markdown typst fences | `8df2d42` and `a0b595b`. `rat-markdown/src/typst.rs` adds the default-off `typst` feature and `TypstFenceRenderer`; failures fall back to source text with diagnostics. Tests in `rat-markdown/tests/typst_fences.rs`: `typst_fence_compiles_to_an_auto_sized_image`, `failed_typst_fence_falls_back_to_source_text`, `fence_file_access_stays_inside_the_caller_root`, `no_color_fence_still_compiles`, `no_color_fence_raster_differs_from_themed_fence`. | Auto-sized compilation, source fallback, rooted `#read`, and the shared colour policy are covered without adding typst to default dependencies. |
| #46 typst theme / `NO_COLOR` | `b82d96c` and `8df2d42`. `rat-typst/src/theme.rs` injects `#set page(fill: …)` and `#set text(fill: …)`, applies a documented monochrome recipe, and puts the auto-page rule before theme fills so document fills win. Tests: `no_color_replaces_chromatic_tokens_with_monochrome`, `auto_page_precedes_theme_fills`, plus `no_color_theme_emits_only_achromatic_fills`, `no_color_and_theme_fills_change_raster_hashes`, `document_fills_override_the_injected_prelude`. | Token injection, `NO_COLOR` behaviour, differing raster hashes, structure without colour, and precedence are all tested. |
| #49 S-expression / remote formula lane | `93f371a`. `docs/spreadsheet-formula-lane-evaluation.md` records: defer S-expression rows, reject remote evaluators, reject URI-fetched code, reject Entangle `$N` aliasing; keep the local A1 engine unchanged. `docs/generated/spreadsheet-formula-lane/decision.tsv` is the checked matrix. `rat-spreadsheet/src/formula/lane_evaluation.rs` tests `formula_values_have_no_pending_or_remote_variant` and `custom_functions_remain_synchronous_and_local`; `tools/check-spreadsheet-formula-lane-evaluation.sh` checks no async/network dependency entered the crate. | The issue's allowed "stay with local A1 formulas only" outcome is recorded with executable constraints and no engine change. |

## Keep-open

| Issue | Landed evidence | Exact remaining gap |
| --- | --- | --- |
| #5 modal focus proof | `0f8c573`. `met-overlay/src/modal.rs` gives `ModalShell` an instance-scoped `data-modal-instance` selector, `role="dialog"`, `aria-modal="true"`, initial focus, a Tab trap, Escape/backdrop close, and focus return; tests `focus_targets_are_scoped_to_the_instance_not_a_global_class` and `open_and_close_scripts_use_the_same_instance_key` pin the scoped selector/key and Tab trap. `dialog.rs` proves the primitive publishes labelled/described targets. | No modal scenario exists in `tools/browser-accessibility-harness`; the `Dialog` primitive itself is not asserted to publish `aria-modal`; mounted focus/Tab/Escape/return receipt is absent. The browser fixture only projects the menu-dialog semantic snapshot, not the live primitive. Blocked on the pinned Chromium identity for execution. |
| #7 target size | `3a5157d`. `themes/rats-theme-tokens.ncl` adds `density_renderer_targets` (CSS pixel, native logical pixel, cell); `ratcore/src/palette/adaptive/targets.rs` projects and checks them; `context.rs::button_targets_use_the_checked_density_floor` asserts `.met-btn` uses the 24 px variable; Iced dialog/listbox/menu/date-picker/time-input tests assert 24 px constants. `docs/theme-token-previews.md` records the WCAG 2.5.8 mapping and spacing-exception cases. | The target-size test covers only `.met-btn` on the Meteorite side and five Iced adapters. Other pointer controls (checkbox, radio, tabs, icon buttons, select, etc.) have no per-control 24 px assertion, and no mounted computed-style geometry test exists. |
| #10 controlled-widget default | `b0ad46d` (on main as the render-count receipt), plus the ledger rule. `docs/generated/elm-widget-default/render-count.tsv` records one `TabSelected`/`ViewportChanged` dispatch over the production showcase; `tools/check-elm-widget-default.sh` executes the receipt, rejects universal `App`/`Runtime` traits, and requires every prop-reactive effect to be named. `legacy-prop-sync-effects.tsv` records five effects. | Three accepted state-reconciliation effects remain: `met-table/src/grid.rs`, `met-datepicker/src/datepicker.rs`, and `met-datepicker/src/time_input.rs`. The issue's own remaining-work note names these three; the default is otherwise enforced mechanically. |
| #12 per-component gallery | `51587c2`, `fa48564`, `ed5626f`. `docs/showcase-component-coverage.md` inventories Meteorite, Subwayrat, and Iced components and their showcase sections; `cargo xtask check showcase-coverage` is wired as the `showcase-coverage` profile and fails on a component without an example; `met-showcase/src/stories.rs` routes 16 rich component stories and presets; `story_router.rs` exposes gallery/story/compare/invalid routes. | `README.md`'s Showcases section does not document how to run the gallery, open a named story, or add a story; it only names the packages and points at the browser portal. The routed story registry covers the 16 rich components, not the full inventoried widget set (the older dedicated showcase sections cover the rest). |
| #13 tiled-render progress view | No implementing commit or module found. `rg` finds no render-progress, accepted-region, watermark, resnapshot, or cancellation projection outside unrelated scrolltile/tiled-layout code. | The entire controlled projection and view are missing: supplied expected geometry/accepted regions/progress, snapshot-plus-watermark replay, duplicate/stale-generation rejection, retention-gap state, cancellation/outcome states, bounded payload checks, typed intents, and replay/cancellation fixtures. |
| #14 story comparison | `ed5626f`. `met-showcase/src/story_router.rs` renders two independent `ThemeScope` panes from `?compare=...`, each with story/state, viewport, theme, motion and a per-pane reset path; `stories.rs` parses two pane settings and tests `comparison_parses_two_independent_pane_settings` and `comparison_rejects_wrong_pane_count_bounds_and_unknown_settings`. | Both panes receive the same `StoryBuildIdentity` (`story_router.rs` lines 42-43), so "one story from two supplied exact builds with separately verified identities" is not implemented. Mounted-browser independence/ID/focus checks and cold-mount one-versus-two-pane timing are also absent. |
| #16 theme context / stylesheet ownership | `c69aa76`, `d4eaaba`, `cc24c41`. `met-core/src/style/context.rs` adds `ThemeProvider::{emit_variables, emit_stylesheet, variable_scope, appearance}` and `ThemeScope`; tests `context_only_provider_emits_no_style_nodes_or_variables`, `scoped_provider_emits_only_the_requested_selector`, `standard_provider_keeps_document_defaults`, `theme_scope_renders_scoped_variables_without_a_root_rule`, and `a_changed_theme_prop_reaches_the_provided_variables`. | No documentation covers standard styling, context-only use, scoped variables, or overlay/portal scope. No mounted-browser fixture verifies computed styles, host root preservation, or two-instance isolation. |
| #27 PTY output integrity | `ccf400a` adds the reference VT oracle; `d251701` adds `render-pty-integrity` and the wide/combining/wrap/clip/resize fixture; `ef5c4a2` requires the wrapped tail to stay visible across resizes. `oracle.rs` has negative tests `deleted_reordered_and_duplicated_content_are_detected`, `wide_and_combining_characters_occupy_real_cells`, `resize_preserves_content_and_exposes_stale_viewports`. `starter-pty-smoke` runs the actual `rat-starter` shell with resize, input, effect, NO_COLOR, cleanup, and missing-TTY cases. `render-retention-pty` drives a `rat-streaming` head/tail buffer through the same PTY path and checks exact visible windows, omission notices, scroll-away, streaming updates, follow resume, and cleanup; `retention_window_rejects_deleted_reordered_and_duplicated_rows` pins the window oracle. | No remaining gap for the issue's listed scenarios. Native shell scrollback, OSC 8, an embedded terminal, browser rendering, and Iced parity stay outside the tested profile by design. |
| #28 splat tracking epic | M1 core (`9aa7639`), M2 Ratatui view (`48adb4b`), M3 CPU Iced fallback (`4379360`), M4 Dioxus canvas (`819db65`), and the triangle CPU work are present. | Tracking issue remains open while #29-#34 retain their gaps below; #33 is entirely unstarted and #30/#31/#32/#34 have backend/evidence work missing. |
| #29 splat-core M1 | `9aa7639`, `a573544`, `5500709`. Generic `PrimitiveKind` (`Gaussian`, `SoftTriangle`, `OpaqueMesh`); bounded PLY/SPLAT/SPZ/OFF loaders; deterministic radix sort; opaque meshes never sort; blended and z-buffer rasterizers; checked goldens; malformed-input and order-independence tests. | The required benchmark receipts for 100k and 1M Gaussians and a roughly 2M-triangle opaque mesh are not recorded in `docs/performance-evidence.md` or a checked artifact. |
| #30 rat-splat M2 | `48adb4b`, `4fa99a6`, `a2f5a7d`. Half-block truecolour/256 painter, typed orbit camera, PNG encoding for `rat-image`, `rat-showcase --splat` with three primitive fixtures, and `docs/generated/splat/terminal-runtime-receipt.txt` (12 frame hashes, `protocol=half-block-truecolor`, `evidence_grade=mounted-terminal-runtime`); `tools/check-splat-runtime.sh` reproduces it under a real PTY. | No Ratzilla half-block proof; no live 1M-splat frame-time measurement at 80x24 or a larger viewport. The Kitty/Sixel path is only an `encode_png` handoff; no test passes a splat frame through `rat-image`'s limits/preparation. |
| #31 iced-splat M3 | `4379360`. `iced-splat` exposes `render_handle`/`splat_image` and a caching `SplatView` over the shared orbit camera; `docs/splat-rendering.md` records the option-A wgpu 27 decision and the tiny-skia fallback. | The opt-in wgpu 27 instanced-quad/triangle shader widget is not implemented (the offline lockfile has no wgpu graph). `iced-showcase` does not mount a splat scene; GPU sort upload, device loss/resize, and 1M frame-time acceptance are absent. |
| #32 met-splat M4 | `819db65`. `met-splat` has the platform-neutral projection/buffer model, stable worker sort, WebGL2/Canvas 2D selection, context-loss cleanup, opaque-mesh pipeline, and host tests; the wasm adapter is compile-checked. | `met-splat` is not a dependency of `met-showcase` and has no showcase scene. Browser runtime receipt, context-loss/restore mounted checks, and wasm bundle-size growth are missing. `docs/splat-rendering.md` names the same gaps. |
| #33 splat M5 advanced features | None. `splat-core` loaders reject SPZ SH degree >0; sorting is CPU-only; no SOG loader, LOD, culling, or GPU sort exists. | GPU radix sort, SH degrees 1-3 with CPU/GPU tolerance goldens, SOG loading, LOD/culling, and the 5M-splat frame-budget receipt are all unimplemented. |
| #34 triangle primitives | `9aa7639`, `5500709`, `819db65`. `splat-core` has `SoftTriangle`/`TriangleMesh`, OFF/COFF and face-bearing PLY loaders, CPU soft-triangle compositing and opaque z-buffer rasterization, plus the met-splat opaque mesh pipeline; rat-showcase's receipt covers the opaque mesh. | Iced and met GPU soft-triangle pipelines, CPU/GPU tolerance matching, per-backend opaque-mesh showcase receipts, the soft-triangle window boundary test on GPU paths, and 2M-triangle frame-time receipts remain. |
| #35 on-twos motion treatment | None. No motion note, pose-clock definition, reduced-motion integration, or gallery stories were found. | The written default-off "on twos" motion note, 12 fps pose clock, pointer-smooth rule, and dialog/popover/menu/tooltip/tabs/accordion/toast/slider stories are all missing. |
| #41 typst preview epic | `b82d96c` compiler/preview, `95cdd59` incremental reload, `a0b595b` Kitty lifecycle seam, `8df2d42` fixtures/effects. Sub-issues #42/#44/#46 are close-ready above. | Epic stays open because #43 (showcase panel), #45 (timing receipt), #47 and #48 (libghostty evidence) have remaining gaps. |
| #43 typst page preview through rat-image | `b82d96c`, `a0b595b`. `Preview`/`PreparedPage` use `rat-image` protocol detection and the checked placeholder; tests `protocols_produce_checked_bytes_or_placeholder`, `raster_limits_reject_oversized_pages`, `draw_path_does_not_compile_or_raster`, `kitty_replacement_deletes_then_transmits_with_reply_suppression`, `kitty_page_change_replaces_instead_of_stacking`, `kitty_cleanup_deletes_each_caller_owned_image_once`. | `rat-showcase` has no default-off `typst` feature or preview panel; only `rat-typst/examples/preview.rs` demonstrates the preview. |
| #45 typst multi-page view/cache | `95cdd59`. `Preview` has page count/index, next/previous/set-page with clamping, a last-good document/page on compile/raster/prepare failure, and a content-hash keyed raster cache; tests `multi_page_navigation_preserves_index_and_caches_rasters`, `unchanged_source_recompile_reuses_the_raster_cache`, `included_file_change_invalidates_the_cached_page`, `compile_error_keeps_last_good_page`, `compile_error_keeps_last_good_page_at_nonzero_index`. | No compile/raster timing receipt for a small and a larger fixture at an 80x24 viewport, as the acceptance sketch requires. |

## Blocked

The rows below have landed implementation and focused tests, but the acceptance
item that remains can only be satisfied with the named external artifact.

| Issue | Landed evidence | Blocker / exact missing evidence |
| --- | --- | --- |
| #17 engineering visual recipes | `c69aa76`. `met-core/src/style/engineering.rs` provides the opt-in `met-engineering` scope, independent brand/action/status roles, square geometry, hard shadows and technical typography; tests `brand_and_action_roles_are_independent`, `engineering_theme_emits_its_roles_as_extra_variables`, `recipes_are_scoped_and_keep_square_geometry`; story `engineering-recipes`. | Mounted-browser checks for the declared cohort, and Kiln #66's zero-unexplained-difference gate before adopting a recipe. Needs the pinned Chromium runtime. |
| #18 rich SVG icons / status | `d4eaaba`, `1a71cff`. `Icon` supports `SvgContent` with multiple shapes and explicit decorative/labelled accessibility; `StatusBadge` accepts caller icon/content, description, and tone without classifying application statuses. Rich story `rich-icon`/`rich-status`; unit tests cover path precedence, tone independence, and supplied content. | Mounted browser fixture verifying SVG structure, dimensions, inherited colour, status text and accessible names. The maintained fixture does not mount these components; pinned Chromium 149 is unavailable. |
| #19 rich display table | `54a3482`. `met_widgets::DataTable` adds `TableCellContent::Rich`, group headers with span validation, per-column/row/group/cell classes, empty state, and stable diagnostics; tests include `valid_groups_and_rows_have_no_diagnostics`, `duplicate_rows_and_cell_mismatches_are_reported`, `duplicate_and_out_of_bounds_group_starts_are_reported`, `rich_cells_preserve_supplied_content_and_class`; story `rich-data-table`. | Mounted fixture for classes/structure, geometry, header associations, selection and callbacks at wide/narrow widths. Blocked on the pinned Chromium runtime and a fixture that mounts the component. |
| #20 responsive navigation rail | `1a71cff`, `ed5626f`. `met-layout/src/navigation_impl.rs` adds compact/expanded/pinned/drawer states, link items, current-page indication, page header, an instance-scoped drawer focus script, and tests `drawer_layout_wins_over_hover_expansion`, `pinned_rail_never_collapses_on_hover_loss`, `nav_items_are_links_with_current_page_indication`, `drawer_focus_entry_traps_tab_and_restores_the_previous_element`; story `navigation-rail`/`page-header`. | Mounted drawer/rail checks for Escape/backdrop, focus restoration, independent instances, modified-click links, and #5's live modal focus. Blocked on the pinned Chromium runtime. |
| #21 read-only code viewer | `6976789` (module restored on main; acceptance tests included). `met-widgets/src/code_viewer.rs` validates supplied spans, rejoins text exactly, preserves final newline/tabs/astral text, and emits typed selection; tests `validated_segments_rejoin_the_supplied_text`, `tabs_empty_lines_and_astral_text_are_preserved`, `span_splitting_a_character_is_rejected`, `overlapping_and_out_of_range_spans_are_rejected`, `line_ranges_resolve_only_to_supplied_coordinates`, `selection_marks_every_covered_line`; story `code-viewer`. | Mounted browser checks for wrap/focus/scroll continuity, pointer/keyboard range selection, and application-owned styling. Blocked on the pinned Chromium runtime. |
| #22 supplied diff view | `6976789`. `met-widgets/src/diff_view.rs` preserves supplied files/hunks/coordinates, supports unified/split, renames, binary/truncated states and annotations; tests `supplied_coordinates_and_paths_survive_without_recomputation`, `wrong_coordinates_are_diagnosed`, `added_line_owning_an_old_coordinate_is_diagnosed`, `renamed_file_retains_both_sides`, `split_rows_pair_removed_and_added_runs_in_order`, `truncation_is_explicit_and_never_implies_review`; story `diff-view`. | Mounted browser checks for selection equivalence, focus/scroll continuity, annotation controls and application-owned styling. Blocked on the pinned Chromium runtime. |
| #23 bounded log view | `6976789`, `8f69c4e`. `met-widgets/src/log_view.rs` implements bounded character retention, source gaps vs retention drops, inert text, search and follow transitions; tests include `empty_read_does_not_become_completion`, `retention_counts_characters_and_splits_only_at_boundaries`, `source_gaps_remain_distinct_from_retention_drops`, `text_resembling_markup_and_ansi_stays_plain_text`, `upward_wheel_stops_follow_but_downward_wheel_never_silently_resumes`, `auto_scroll_script_targets_the_mounted_instance_and_does_not_run_effects`; story `log-view`. | Mounted browser checks for controlled updates, cleanup, selection/copy and styled layout. Blocked on the pinned Chromium runtime. |
| #24 dependency graph | `1a71cff`, `8f69c4e`. `met-widgets/src/dependency_graph.rs` provides the renderer-neutral projection, graph and list modes, deterministic bounded layout, cycle/duplicate/dangling diagnostics, and per-instance keyboard focus; tests `branch_and_merge_keep_stable_input_order_and_width`, `cycles_fall_back_without_edges`, `unavailable_topology_never_fabricates_edges`, `parallel_width_over_bound_falls_back_to_graph_with_diagnostic`, `arrow_home_and_end_navigation_clamps_without_wrapping`, `focus_script_targets_the_instance_and_node_without_effects`; story `dependency-graph`. | Mounted fixtures for linear/branching/merging/disconnected/empty DAGs, list-mode markers, narrow/dark/reduced-motion layouts and stale-selection behavior. Blocked on the pinned Chromium runtime. |
| #25 board selection / move requests | `1a71cff`, `8f69c4e`. `met-widgets/src/board_view.rs` keeps caller-owned selection, range selection, display-only lanes, typed `BoardMoveRequest`, snapshot-generation binding, IME-safe Escape and drag/drop parity; tests `selection_is_retained_in_snapshot_order_and_unknown_ids_are_dropped`, `range_selection_is_inclusive_and_ordered`, `allowed_move_requests_carry_generation_and_exact_ids`, `display_only_and_undeclared_destinations_are_rejected_with_reasons`, `stale_or_foreign_items_never_resolve_to_another_item`, `move_requests_only_apply_to_the_same_generation_and_identities`, `ime_composition_does_not_cancel_board_state_on_escape`; story `board-view`. | Mounted empty/bounded/long-label/pending/narrow/keyboard fixtures, pointer drag-session checks, and live nested-control/IME coexistence. Blocked on the pinned Chromium runtime. |
| #26 fact/record/activity/peek | `1a71cff`. `record_views.rs` distinguishes empty, zero, false, missing, redacted and unavailable; bounds depth/text; keeps redacted copy requests out; and treats unknown totals as unknown. Tests `empty_zero_false_missing_redacted_and_unavailable_stay_distinct`, `redacted_values_are_never_copyable`, `text_truncation_is_character_bounded`, `nested_fields_are_bounded_without_a_json_fallback`, `activity_total_unknown_is_not_zero`; `record_peek.rs` test `states_remain_distinct_including_empty_and_unavailable`; stories `fact-grid`, `record-inspector`, `activity-list`, `record-peek`. | Mounted loading/empty/partial/error/redacted/nested/long-content fixtures in narrow/light/dark presentations, including late-result rejection and focus lifecycle. Blocked on the pinned Chromium runtime. |
| #36 libghostty-vt oracle | `ccf400a`. The reference interpreter `rats-reference-vt-oracle-v1` reconstructs cells, scrollback, images, placements and responses; `kitty-conformance` covers chunked transmit, sizing, RGBA8, place/resize, delete/replace/cleanup, Unicode placeholders, malformed data and `q=2`; one case runs through a real PTY. `ghostty_vt_oracle()` names the exact dependency and fails closed. | `libghostty-vt 0.2.2` is not pinned or vendored and the default backend needs Zig/libghostty; the local store has only the 0.1.0 C library. The issue's requested libghostty-backed receipt cannot be produced. |
| #37 Kitty image lifecycle | `0b99a9c`. `rat-image/src/kitty_lifecycle.rs` implements caller-owned bounded IDs, `q=2` transmit/place/delete/cleanup, replacement, `Rgba8` `f=32`, Unicode placeholders, and `prepare_kitty_cleanup`; tests in `rat-image/src/tests/kitty_lifecycle.rs` cover transmit, stale IDs, RGBA, replacement, cleanup and placeholder cells. `kitty-conformance` verifies the same lifecycle through the reference oracle, including one real-PTY transmit. | The issue's dependency text asks for lifecycle evidence through the #36 libghostty-vt oracle, not only the reference interpreter. Same `libghostty-vt` blocker as #36. |
| #40 Makepad Relax evaluation | `93f371a`. `docs/relax-edit-loop-evaluation.md`, `docs/generated/relax-evaluation/targets.tsv`, `decision.txt` and `tools/check-relax-evaluation.sh` record the pinned source revision, MIT licence, per-target shape, no-adoption decision, and the absence of any Relax reference in release/CI. | The execution cell is unmeasured: no `relax` binary or release artifact exists, and the pinned 579 MB source build was not provisioned. Without a run, "which crates run/fail" and live-edit state preservation have no receipt. |
| #47 typst incremental/live reload | `95cdd59`. `Preview::refresh_if_changed`/`needs_refresh` reuse the retained World/font book and evict comemo; `watch.rs` captures bounded caller-driven source snapshots, rejects paths outside the root and symlink escapes, and observes missing includes becoming available. Tests `incremental_refresh_skips_unchanged_source_and_reuses_the_world`, `failed_incremental_refresh_does_not_recompile_the_same_error`, `source_snapshots_track_include_edits`, `source_snapshots_observe_a_missing_include_becoming_available`, `source_snapshot_rejects_paths_outside_the_root`, `source_snapshot_rejects_symlink_escapes_but_allows_interior_links`; pages use the checked Kitty replacement seam. | The acceptance's "#36 oracle: no leftover placements after a typst change" evidence is absent. Same `libghostty-vt` blocker. |
| #48 typst fixture compilation / oracle hook | `8df2d42`, `a0b595b`. In-process fixtures no longer rely on a typst CLI: `compiles_fixture_and_rasterizes_png`, `raster_and_fixed_date_are_reproducible`, `exported_typst_document_compiles_in_process`, `raster_limits_reject_oversized_pages`, `protocols_produce_checked_bytes_or_placeholder`, and the NO_COLOR hash tests. The old CLI tests remain as optional cross-checks and may still skip. | The final acceptance item, feeding typst-produced Kitty bytes into the #36 libghostty-vt oracle (image count, placement rectangle, no leftovers after a page change), is not implemented. Same `libghostty-vt` blocker. |

## Notes for the decision

- The close-ready set is deliberately small. Many "landed" issues have
  implementation commits and focused tests but still have a named acceptance
  item in their own checklists; those are keep-open or blocked rather than
  closed on partial evidence.
- The largest shared blocker is the pinned Chromium identity. Issues #5 and
  #17-#26 all have the same remaining evidence class: a mounted-browser
  receipt at `Chrome/149.0.7827.53`, and a fixture that actually mounts the
  component under test.
- The second shared blocker is `libghostty-vt`. #36, #37, #47 and #48 are
  implemented or partially implemented against the reference interpreter, but
  their own text requires the libghostty-backed oracle. Provisioning the
  crate (and Zig for its default build) would unblock all four together.
- No issue in this audit was closed or commented on. The parent decides which
  close-ready rows to close and whether the keep-open/blocked rows should
  receive status comments.

## Addendum: 2026-12-07 re-audit at `f485d85`

Re-audited the still-open set against `f485d85` after the Wave 4/5 commits. The
nine close-ready rows above (#6, #11, #15, #38, #39, #42, #44, #46, #49) are now
closed. The 34 open issues are the prior 19 keep-open and 15 blocked rows.

**No issue is newly close-ready at `f485d85`.** The post-audit commits narrowed
some gaps without satisfying an issue's full acceptance list:

- #27 (terminal output integrity): `terminal-integrity` is now a ported xtask
  check (`30eb540`, `fa11301`) and the checked receipt is deterministic with
  three renderer checkpoints. The harness still covers only
  wide/combining/emoji/wrap/clip/order/cleanup; retained head/tail omissions,
  omission notices, scroll-away/follow-resume, and `rat-streaming` retention
  cases are absent.
- #33 (advanced splats): CPU SH degrees 1–3 (`c98ac61`), CPU LOD/culling/target
  budgets (`7bd7737`), wiring through the three CPU backends (`c5221b8`), and a
  byte-stable SH PLY export test (`23f8abe`) landed. Acceptance still requires
  GPU radix sort, CPU/GPU SH tolerance goldens, a SOG loader, and the 5M-splat
  frame-budget receipt.
- #34 (triangle primitives): triangle/mesh edge-case hardening (`a2ab4ca`) and
  the SH/LOD CPU wiring (`c5221b8`) landed. The GPU soft-triangle pipelines,
  per-backend opaque-mesh showcase receipts, and 2M-triangle frame-time receipts
  remain.
- #29, #30, #31, #32, and #28 retain their recorded gaps: M1 benchmark
  receipts, Ratzilla/1M-splat terminal proof, the wgpu 27 shader widget, a
  mounted `met-splat` showcase, and the epic remain open.

All other keep-open and blocked rows are unchanged by the post-audit commits.
The pinned Chromium identity still governs #5 and #17–#26, `libghostty-vt` still
governs #36, #37, #47, and #48, and the unprovisioned Relax binary still governs
#40.

This addendum is another static source/test/doc audit; no test suite was run and
no GitHub issue was closed, commented on, labelled, or edited.

## Addendum: 2026-12-07 Wave 6 re-audit at `a2fa254`

Re-audited all 34 open issues against `a2fa254` after the Wave 5/6 commits
(`32a2e72`, `912dcfb`, `569883c`, `0c0bd4e`, `2787568`, `725ab65`, `984e630`,
`0130af2`, `a2fa254`). This is another static source/test/doc audit; no test
suite was run and no GitHub issue was closed, commented on, labelled, or edited.
This section supersedes the counts and gap statements in the `f485d85`
addendum.

Counts at `a2fa254`: **4 close-ready**, **14 keep-open**, **16 blocked**.

### Closed at the Wave 6 closeout

The four close-ready issues above were closed, then three more code-side gaps
were closed after `6106705`:

| Issue | Closing evidence |
| --- | --- |
| #7 target size | `216bb40`: five remaining pointer-target floors and `every_cursor_pointer_selector_is_registered`, which rejects any new unregistered `cursor: pointer` selector; stale exceptions are rejected. |
| #10 controlled-widget default | `ee799ff`, `6eba99b`, `c4032b2`, `b934b54`, `6106705`: date/time/table state is derived from props; log-view follow suppression is derived from the snapshot generation. `tools/check-elm-widget-default.sh` reports 4 named external side effects and zero state-reconciliation effects. |
| #12 per-component gallery | Closed from the table above; 66-entry inventory, full anchors, 16 story presets, README route docs and `showcase-coverage`. |
| #27 PTY output integrity | Closed from the table above; four-checkpoint real-PTY retention receipt, negative window test, `terminal-integrity` profile. |
| #29 splat-core M1 | `c8ee5ca`: checked CPU benchmark receipts for 100k/1M Gaussians and the ~2M-triangle mesh; `tools/check-splat-bench.sh policy`; GPU/WebP/SOG explicitly blocked. |
| #30 rat-splat M2 | `0b57657`: `SplatFrame::present` through `rat_image::prepare_terminal_image`, Kitty/iTerm2/Sixel admitted bytes and fallback tests, checked PTY receipt; `c8ee5ca` records the 1M frame at 80x24 and 200x60. |
| #43 typst preview through rat-image | Closed from the table above; default-off panel, protocol tests, last-good page and purity. |
| #45 typst multi-page/cache/timing | Closed from the table above; checked 80x24 timing receipt, cache/navigation tests and Kitty replacement seam. |

### Newly close-ready

| Issue | Evidence at `a2fa254` | Close rationale |
| --- | --- | --- |
| #12 per-component gallery | `32a2e72`, `0130af2`, `a2fa254`. `meteorite/crates/met-showcase/src/coverage.rs` holds `COMPONENT_EXAMPLES` (66 entries), `GALLERY_SECTION_BY_COMPONENT`, and the tests `every_component_example_has_a_gallery_section` and `gallery_section_anchors_are_derived_from_rendered_titles`; `StoryIndex` renders an anchor for every component. `docs/showcase-component-coverage.md` is the checked inventory, `docs/showcase-edge-coverage.md` records supported edge states, and `stories.rs` lists 16 rich story presets with named state lists. `README.md` documents `cargo run -p met-showcase`, `?story=`, `?compare=` and the add-a-widget steps. `cargo xtask check showcase-coverage` is wired as the `showcase-coverage` profile; native extractor tests replace the shell `--self-test`. | Inventory, one routed example per inventoried component, state coverage, controlled story presets, documented launch/routing/add-story commands, and the fail-closed source rail are all present. |
| #27 PTY output integrity | `912dcfb`, `569883c`. `render-retention-fixture` and `render-retention-pty` drive `rat-streaming` head/tail retention through a real PTY at four checkpoints (12/28/44/52 records), checking exact visible windows, omission-notice counts, scroll-away, streaming updates, follow resume, order and alternate-screen cleanup. The negative test `retention_window_rejects_deleted_reordered_and_duplicated_rows` proves deleted/reordered/duplicated rows fail. `docs/generated/terminal-integrity/receipt.txt` carries the `retention-pty` line, `tools/check-terminal-integrity.sh runtime` rebuilds and compares it, and the `terminal-integrity` check is ported into the workspace/xtask profiles. The existing starter/renderer PTY cases still cover resize, wide/combining characters, wrapping/clipping and cleanup. | The Wave 5 gap (retained head/tail omissions, omission notices, scroll-away/follow-resume, streaming retention) is closed and pinned by a negative oracle test and a checked receipt. |
| #43 typst preview through rat-image | `984e630` (with `b82d96c`, `a0b595b`). `rat-showcase` gains a default-off `typst` feature (`typst = ["rat-typst/compiler"]`) and `typst_panel.rs`; the tab compiles only on the update path, paints prepared status/diagnostics without work, keeps the last good page on failure, and writes prepared bytes after the draw. Tests `panel_compiles_the_two_page_fixture_and_paints_without_work`, `every_supplied_protocol_prepares_admitted_bytes` (Kitty/iTerm2/Sixel/None), `compile_failure_keeps_the_last_good_page` and `resize_updates_the_bounds_without_changing_the_raster`; earlier rat-typst tests cover protocol bytes, the placeholder, raster limits and replacement cleanup. `rat-typst/README.md` documents the panel and explicitly withholds the #36/#48 live-terminal claims. | The default-off showcase panel was the only Wave 5 gap; compile/raster are off the draw path, all four protocol facts and the text placeholder are exercised, and the documentation does not overclaim. |
| #45 typst multi-page/cache/timing | `95cdd59`, `984e630`. `docs/generated/typst/timing-receipt.txt` records small (1 page) and large (3 pages) fixtures at `viewport=80x24` with compile microseconds, raster microseconds, raster dimensions and content hashes; `tests/timing_receipt.rs` checks both rows, positive times, bounds and hashes, and `tools/check-typst-timing-receipt.sh` regenerates/compares the deterministic fields. `tests/compiler.rs` keeps `multi_page_navigation_preserves_index_and_caches_rasters`, `unchanged_source_recompile_reuses_the_raster_cache`, `included_file_change_invalidates_the_cached_page`, and the last-good-page/failure tests; page replacement uses `write_kitty_replacement`. | The only Wave 5 gap was the timing receipt; it now exists at the required viewport with a checked rail, and the earlier navigation/cache/last-good/lifecycle evidence still holds. |

### Keep-open (10; #7, #10, #29 and #30 closed)

The #7, #10 and #29 rows below are retained from the `a2fa254` audit for
history; they were closed at `6106705` with the evidence in the closed table
above. #13 and #35 also closed their code-side gaps at `6106705`; only mounted
browser evidence remains for them. #30 is closed: its rat-image limits and 1M
frame receipt landed in `0b57657`/`c8ee5ca`. #43 and #45 are closed, so #41's
only remaining dependencies are #47 and #48.

| Issue | Evidence at `a2fa254` | Exact remaining gap |
| --- | --- | --- |
| #5 modal focus proof | `0f8c573`. `met-overlay/src/modal.rs` now sets `role="dialog"` and `aria-modal="true"` on `ModalShell`, keeps the instance-scoped selector, initial focus, Tab trap, Escape/backdrop close and focus return; tests pin the scoped selector/key and Tab trap, and `dialog.rs` proves the labelled/described targets. | No modal scenario in the mounted-tabs harness; Meteorite does not assert the primitive's `aria-modal`/trap/return itself; the mounted focus receipt needs the pinned Chromium runtime. |
| #7 target size | `32a2e72`. `met-core/src/style/context.rs` adds `TARGET_SIZE_CONTROLS` and `every_pointer_control_keeps_the_checked_density_floor` over 20 controls, with CSS floors in `core.css`; `themes/rats-theme-tokens.ncl` carries the per-renderer mapping and `docs/theme-token-previews.md` states the Apple/touch scope. | The registry is not exhaustive: `.met-tree-toggle` (1.25em, no floor), `.met-table-th-sortable`, `.met-context-menu [data-component="context-menu-item"]`, `.met-command-palette-item` and `.met-knowledge-graph-node` are pointer-operable with no `min-block-size`/`min-inline-size`, and no test fails a new `cursor: pointer` selector that lacks a floor. The "any control" criterion is therefore not enforced yet. |
| #10 controlled-widget default | `b0ad46d` plus the ledger. `docs/generated/elm-widget-default/render-count.tsv` and `tools/check-elm-widget-default.sh` enforce the default; `legacy-prop-sync-effects.tsv` still records three effects. | The three accepted state-reconciliation effects remain in `met-table/src/grid.rs`, `met-datepicker/src/datepicker.rs` and `met-datepicker/src/time_input.rs`. |
| #13 tiled-render progress view | `0c0bd4e`, `2787568`. `ratcore/src/render_progress.rs` implements the bounded projection (generation checks, duplicate/overlap handling, snapshot-plus-watermark replay, retention gaps, distinct completion/cancellation/artifact states, limits) with tests such as `duplicate_delivery_does_not_change_coverage_or_allocate_a_region`, `snapshot_plus_watermark_replay_matches_uninterrupted_history`, `a_retention_gap_requires_a_snapshot_and_blocks_contiguous_events`, `cancellation_states_remain_distinct` and `oversized_geometry_and_invalid_regions_are_refused`; `met-widgets/src/render_progress.rs` adds the controlled view and intent controls. | No projection/intent contract document, no fake application adapter proving view/paint/replay do not perform downstream effects, no showcase fixture/gallery registration, and no mounted-browser evidence for image updates, keyboard access, accessible descriptions or responsive layout. |
| #14 story comparison | `32a2e72`. `stories.rs` adds `StoryBuildIdentities` with `comparison_uses_two_separately_verified_build_identities`, `a_missing_right_manifest_never_inherits_the_left_identity` and `a_wrong_right_manifest_stays_unverified_without_relabelling`; `story_router.rs` gives each pane its own identity. | Mounted-browser independence/ID/focus/reset checks and cold-mount/accepted-interaction one-versus-two-pane timing are still absent. |
| #28 splat epic | M1 core, M2 Ratatui, M3 CPU Iced fallback, M4 Dioxus canvas, terminal Ratzilla view, met-showcase mount and triangle CPU work are present. | Tracking issue stays open while #29–#34 retain their gaps below. |
| #29 splat-core M1 | Generic primitive enum, bounded loaders, deterministic sort, opaque z-buffer and blended raster, checked goldens and malformed/order-independence tests remain as recorded. | No benchmark receipts for 100k/1M Gaussians or the roughly 2M-triangle opaque mesh. |
| #30 rat-splat M2 | `725ab65`. `rat-ratzilla/src/splat.rs` renders the truecolor half-block panel behind `?view=splat` with shared orbit/zoom/reset keys and byte-stable tests (`the_ratzilla_view_is_byte_stable_for_a_fixed_camera_and_size`, `orbit_and_reset_change_and_restore_the_ratzilla_buffer`); `rat-splat/examples/frame_time.rs` emits a `rats.splat-frame-time.v1` receipt. | No checked 1M-splat frame-time receipt at 80x24 and a large viewport, and no test that passes a splat frame through `rat-image` limits/preparation (the Kitty/Sixel path is still only an `encode_png` handoff). |
| #31 iced-splat M3 | The shared orbit camera, `SplatView` caching and documented option-A decision remain. | The opt-in wgpu 27 instanced shader widget is still absent (no wgpu graph in the offline lockfile); no iced-showcase mount, device-loss/resize handling or 1M frame-time receipt. |
| #32 met-splat M4 | `725ab65`, `0130af2`, `a2fa254`. `met-showcase/Cargo.toml` depends on `met-splat`; `met-showcase/src/splat.rs` mounts Gaussian and opaque-mesh canvases with checked fixture digests and a routed `Splat Canvas` section; the wasm adapter is compile-checked. | Browser runtime receipt, worker-sort main-thread timing on the 1M fixture, mounted context-loss/restore checks, wasm bundle-size growth and desktop/mobile shell fallback evidence are missing. `docs/splat-rendering.md` still says the showcase mount is missing. |
| #33 splat M5 | `725ab65`. `splat-core/src/chunks.rs` adds bounded spatial chunks and `select_lod_with_chunks`/`render_scene_with_chunks`; tests `chunks_behind_the_camera_are_skipped_without_visiting_primitives`, `chunked_selection_and_render_match_the_full_scan_byte_for_byte`, `opaque_meshes_keep_submission_order_and_have_no_chunks` and `chunked_rendering_requires_lod_options` pin the CPU path. | GPU radix sort, CPU/GPU SH tolerance goldens, a SOG loader, and a measured 5M-splat frame budget remain unimplemented or unrecorded. |
| #34 triangle primitives | The CPU soft-triangle/opaque z-buffer path, OFF/COFF and face-bearing PLY loaders, met-splat opaque pipeline and terminal receipt remain. | GPU soft-triangle pipelines, CPU/GPU tolerance matching, per-backend opaque-mesh receipts (Iced/met) and 2M-triangle/soft-triangle frame-time receipts are missing. |
| #35 on-twos motion | `0c0bd4e`. `ratcore/src/motion_twos.rs` implements the default-off 12 fps pose clock, reduced-motion instant resolution, pointer-smooth menu/slider positions and per-component pose budgets with tests `twelve_poses_take_exactly_one_second`, `the_default_resolution_is_not_on_twos`, `reduced_motion_overrides_an_explicit_request`, `every_required_story_declares_its_budget` and `overlay_evidence_forbids_opacity_fades`. | The written motion note, default-off gallery stories for dialog/popover/menu/tooltip/tabs/accordion/toast/slider with recorded pose counts and durations, and the opt-in story isolation are still missing. |
| #41 typst preview epic | `b82d96c`, `95cdd59`, `a0b595b`, `8df2d42`, `984e630`. #43 and #45 are now close-ready; #42/#44/#46 are closed. | The epic stays open because #47 and #48 still need the libghostty-vt oracle. |

### Blocked (16)

| Issue | Evidence at `a2fa254` | Blocker / exact missing evidence |
| --- | --- | --- |
| #16 theme context / stylesheet ownership | `c69aa76`, `d4eaaba`, `cc24c41`, `32a2e72`. Context-only/scoped variables and appearance APIs are tested, and `docs/meteorite-theme-ownership.md` now documents standard, context-only, scoped and overlay/portal use. | The mounted-browser fixture for context-only/scoped computed styles, host-root preservation and two-instance isolation is still absent. Pinned Chromium runtime. |
| #17 engineering visual recipes | Opt-in `met-engineering` scope, independent roles, square geometry and `engineering-recipes` story remain. | Mounted browser cohort evidence and Kiln #66's zero-unexplained-difference gate. Pinned Chromium. |
| #18 rich SVG icons / status | `d4eaaba`, `1a71cff`. Multi-shape SVG, decoration/label split and caller-owned status remain tested. | Mounted browser fixture for SVG structure, dimensions, inherited colour and accessible names. Pinned Chromium. |
| #19 rich display table | `54a3482`. Rich cells, groups, diagnostics and story remain. | Mounted fixture for classes/structure, geometry, associations, selection and callbacks. Pinned Chromium. |
| #20 responsive navigation rail | `1a71cff`, `ed5626f`. Compact/expanded/pinned/drawer states and focus script remain. | Mounted drawer/rail checks for Escape/backdrop, focus restoration, independent instances and modified-click links. Pinned Chromium. |
| #21 read-only code viewer | `6976789`. Span validation, exact rejoin, Unicode/tab preservation and typed selection remain. | Mounted browser checks for wrap/focus/scroll continuity, pointer/keyboard range selection and application-owned styling. Pinned Chromium. |
| #22 supplied diff view | `6976789`. Supplied coordinates, unified/split, renames and truncation remain. | Mounted browser checks for selection equivalence, focus/scroll continuity and annotation controls. Pinned Chromium. |
| #23 bounded log view | `6976789`, `8f69c4e`. Bounded retention, source gaps, inert text, search and follow remain. | Mounted browser checks for controlled updates, cleanup, selection/copy and styled layout. Pinned Chromium. |
| #24 dependency graph | `1a71cff`, `8f69c4e`. Deterministic layout, cycle/dangling diagnostics and keyboard focus remain. | Mounted DAG fixtures for linear/branching/merging/disconnected/empty, list markers, narrow/dark/reduced-motion and stale selection. Pinned Chromium. |
| #25 board selection / move requests | `1a71cff`, `8f69c4e`. Caller-owned selection, typed move requests, generation binding and IME handling remain. | Mounted empty/bounded/long-label/pending/narrow/keyboard fixtures and drag/drop parity. Pinned Chromium. |
| #26 fact/record/activity/peek | `1a71cff`. Distinct empty/zero/false/missing/redacted/unavailable states, bounded text and typed intents remain. | Mounted loading/empty/partial/error/redacted/nested/long-content fixtures in narrow/light/dark, including late-result rejection. Pinned Chromium. |
| #36 libghostty-vt oracle | The reference interpreter, Kitty conformance corpus, real-PTY case and fail-closed `ghostty_vt_oracle()` remain. | `libghostty-vt 0.2.2` is not pinned or vendored; the default build needs Zig/libghostty and the local store has only 0.1.0. |
| #37 Kitty image lifecycle | `0b99a9c`. Caller-owned IDs, delete/re-place, `q=2`, RGBA8, placeholders and cleanup remain tested through the reference oracle. | The issue asks for lifecycle evidence through the #36 libghostty-vt oracle; same missing dependency. |
| #40 Makepad Relax evaluation | `93f371a`. Evaluation docs, targets and the no-adoption decision remain. | No `relax` binary/release artifact and the pinned 579 MB source build was not provisioned; execution cell is unmeasured. |
| #47 typst incremental/live reload | `95cdd59`. World/font reuse, comemo eviction, bounded source snapshots, symlink/path refusal and Kitty replacement seam remain tested. | The #36 oracle assertion for leftover placements after a typst change is still blocked on libghostty-vt. |
| #48 typst fixture compilation / oracle hook | `8df2d42`, `a0b595b`. In-process fixture compilation, hashes, raster limits, placeholder and NO_COLOR tests remain. | Feeding typst-produced Kitty bytes into the #36 libghostty-vt oracle (image count, placement rectangle, no leftovers after a page change) is not implemented; same dependency blocker. |

The pinned Chromium identity still governs #5 and #16–#26, `libghostty-vt`
still governs #36, #37, #47 and #48, and the unprovisioned Relax binary still
governs #40.

### Wave 6 code-side closure follow-up

`8b7329c` (with `c80ee64`, `ea0226f`, `7d2ee1b`, `0a84f04`) closes the
code-side gaps recorded for #13 and #35:

- #13: `docs/render-progress-contract.md` defines the projection/intent
  ownership. `met-showcase/src/render_progress.rs` mounts the controlled view
  over five checked frame-progress fixtures (`rendering`, `retention-gap`,
  `completed`, `cancelled`, `artifact-unavailable`) with pinned identity
  strings. The fake adapter proof lives in the met-widgets tests, and the
  completed phase no longer offers `cancel`.
- #35: `docs/motion-twos.md` defines the default-off treatment, pose clock,
  budgets, pointer rule and adapter ownership. `met-showcase/src/motion.rs`
  mounts the eight required stories with pinned pose identities, and the doc
  test keeps the written budget and story tables in sync with the reducer.
- The coverage registry now builds in production, so the showcase binary can
  mount the routes; the missing `RenderProgressView` showcase example is gone.

Remaining evidence for both issues is the mounted-browser run in the pinned
Chromium runtime: image updates, keyboard access, accessible descriptions and
responsive layout for #13; default-off/opt-in story pixels and layout for #35.

## Addendum: 2026-12-07 Wave 11 re-audit at `4001799`

Re-audited the five Wave 11 issues (#36, #37, #47, #48, #40) and the issues
those commits can affect against main `4001799` (full SHA
`4001799398fc5581a413ec2f976227598d47516f`). This is a static source/test/doc
audit: no test suite, build, PTY run, or GitHub action was executed, and no
GitHub issue was closed, commented on, labelled, or edited.

Wave 11 evidence is `8836860` (`libghostty-vt` oracle and Relax execution
receipts), `3293b9d`/`4da3cc0`/`e85fe5c` (check-parity receipts), and
`4001799` (pinned Chrome for Testing provisioning). Before this audit the four
typst/terminal issues and #40 were `blocked` in the Wave 6 table; #41 was
`keep-open`. After this audit:

| Status | Count | Issues |
| --- | ---: | --- |
| Close-ready | 3 | #37, #47, #48 |
| Keep-open, no external blocker | 3 | #36, #40, #41 (contingent on #47/#48) |
| Unchanged browser blocker | 15 | #5, #13, #14, #16–#26, #35 |
| Unchanged splat work | 5 | #28, #31–#34 |

The repository still reports 26 open issues at `4001799`; this audit changes
close-readiness, not issue state.

### Close-ready

| Issue | Evidence at `4001799` | Close rationale |
| --- | --- | --- |
| #37 Kitty image lifecycle | `0b99a9c`. `rat-image/src/kitty_lifecycle.rs` implements caller-owned bounded IDs (`ids_reject_zero_and_allocator_is_bounded_without_ambient_state`), checked `i`/`p` ids with `q=2` (`transmit_uses_checked_ids_quiet_and_chunk_continuations`), `Rgba8` `f=32` (`rgba8_transmit_declares_format_and_source_dimensions`), delete/place/replace (`delete_place_and_replace_emit_checked_quiet_lifecycle_commands`), deduplicated bounded cleanup (`cleanup_deduplicates_image_ids_and_is_bounded`), and opt-in Unicode placeholders (`unicode_placeholder_emits_diacritics_and_requires_bounded_cells`). `rat-typst/tests/compiler.rs` pins the preview replacement seam: `kitty_replacement_deletes_then_transmits_with_reply_suppression` (exact `a=d,d=I,q=2` prefix), `kitty_page_change_replaces_instead_of_stacking`, and `kitty_cleanup_deletes_each_caller_owned_image_once`. The Wave 11 libghostty run reports `pass=11 fail=0`, including `delete-lifecycle`, `replace`, `cleanup`, `unicode-placeholder` (2 cells, fg `42,0,0`), and `response-suppression`. | Every lifecycle acceptance item is implemented and tested; the issue's evidence dependency is satisfied by the libghostty-backed receipt, not byte vectors alone. The checked `docs/generated/terminal-image/compatibility.tsv` rows still describe the checked rail as `reference-oracle conformance only`; that is an accurate non-claim about the checked rail, and the separate receipt supplies the libghostty-backed evidence. |
| #47 typst incremental/live reload | `95cdd59`. `Preview::refresh_if_changed`/`needs_refresh` reuse the retained world and font book, evict comemo, and expose `skips`/`world_reuses`/`evictions`; tests `incremental_refresh_skips_unchanged_source_and_reuses_the_world` (asserts `world_reuses == 1`, `evictions == 2`), `failed_incremental_refresh_does_not_recompile_the_same_error`, `multi_page_navigation_preserves_index_and_caches_rasters`, `unchanged_source_recompile_reuses_the_raster_cache`, `included_file_change_invalidates_the_cached_page`, and the last-good-page tests. `watch.rs` is a caller-driven, bounded (`DEFAULT_MAX_WATCHED_FILES = 4_096`) snapshot adapter: `source_snapshots_track_include_edits`, `source_snapshots_observe_a_missing_include_becoming_available`, `source_snapshot_rejects_paths_outside_the_root`, `source_snapshot_rejects_symlink_escapes_but_allows_interior_links`. The filesystem effects are inventoried as `effect.rat-typst.compiler-watch-files` and `effect.rat-typst.compiler-watch-paths` in `crates/rats-verify/src/host_portability/inventory.rs`; no `typst watch` subprocess exists. The Wave 11 typst oracle loads a two-page document through `Preview`, changes page and source, and asserts one placement at `80x24`, one image, and `cleanup=empty` with `responses=0`. | All acceptance items are present: world/font reuse, comemo eviction, caller-owned bounded watch, last-good page, delete/re-place, #36-oracle no-leftover evidence, no CLI subprocess, and recorded effects. "Does not block input" is structural: the adapter is caller-polled with no watcher thread; no input-latency receipt is claimed. |
| #48 typst fixture compilation / oracle hook | `8df2d42`, `a0b595b`, `8836860`. `rat-typst/tests/compiler.rs` is `#![cfg(feature = "compiler")]` and compiles in process with a fixed datetime; `compiles_fixture_and_rasterizes_png`, `raster_and_fixed_date_are_reproducible`, `exported_typst_document_compiles_in_process`, `raster_limits_reject_oversized_pages`, `protocols_produce_checked_bytes_or_placeholder`, and the NO_COLOR tests pin blake3 hashes (`SNAPSHOT_HASH`, `EXPORT_ROUND_TRIP_HASH`) and bounds. `draw_path_does_not_compile_or_raster` keeps compile/raster out of `Widget::render`; the CLI tests remain optional cross-checks. The Wave 11 `typst_oracle` bin feeds typst-produced Kitty bytes into real `libghostty-vt 0.2.2`: it asserts first-page image id 42, 80-column placement, page-count 2, a single placement after page change and source change, image presence, `q=2` with no response bytes, and cleanup that removes both placement and image data. | Every acceptance item is covered in-repo except the oracle step, which now has a libghostty-backed receipt with pinned crate/library/harness hashes. The oracle is out-of-tree, but this issue asks that typst output be fed to that oracle, not that the oracle be a checked dependency. |

### Keep-open

| Issue | Evidence at `4001799` | Exact remaining gap |
| --- | --- | --- |
| #36 libghostty-vt oracle | The out-of-tree `ghostty-oracle` ran the 11 `kitty-conformance` cases through `libghostty-vt 0.2.2` (`pass=11 fail=0`, `pty_capture=pass`) and `typst_oracle` passed the two-page replacement/cleanup check. `docs/generated/libghostty-oracle/receipt.txt` pins the crate/sys crate digests, Ghostty `a887df42`, Zig `0.15.2`, `.a`/`.so`/header hashes, and harness source digests. The crate's public API does not expose the reference oracle's source-format/chunk counters; the provisioning doc records that limitation rather than claiming parity. | The oracle is not added to the repository. `tools/host-portability-terminal-smoke/src/bin/kitty-conformance.rs` and `oracle.rs` still run `rats-reference-vt-oracle-v1`; `ghostty_vt_oracle()` and `tools/check-terminal-integrity.sh` remain fail-closed (`docs/generated/terminal-integrity/receipt.txt` line 2: `ghostty_vt=unavailable`). The dependency audit also did not confirm the Nix devshell: the build ran under `/tmp/wave11-ghostty-relax` with rustc 1.96.1 and Zig 0.15.2. Remaining work is one of the provisioning doc's two paths: pin `libghostty-vt` plus Zig as a dev-only feature and wire the checked harness, or check in a prebuilt static library behind the same feature. An out-of-tree evaluation receipt does not satisfy "add a dev/test-only terminal-state oracle". |
| #40 Makepad Relax evaluation | `8836860`. `docs/generated/relax-evaluation/execution.txt` records the pinned `dec2c5b0` archive (`10,974,791` bytes, 46,581,132 extracted, 958,955 Rust lines), build (164.2 s + 2.8 s relink), binary SHA-256 `aa57593b…`, and per-target PTY results: `rat-starter` `ran-no-frame` (exit 0 on `q`, 29 `E0539` in `ratatui-core 0.1.2`), `rat-showcase` `ran-partial-frame` (150.1 s, UI fragments, `q` did not exit), `iced-showcase` `started-event-loop` (winit host-library panics, then `E0491` in `roxmltree` with the 64-bit X11 path, alive at checkpoint), and `met-showcase` `not-applicable` (no wasm32). `targets.tsv`, `decision.txt` (`decision=no-go`, `blocker=none`, `execution=measured`), and `tools/check-relax-evaluation.sh` keep the no-adoption decision and the absence of any build/release/CI reference. | The live-edit acceptance item is unmeasured: the receipt states `state_preservation=not tested; the run cells above are execution evidence only`. No function-body edit was patched into a running process, so "whether function-body edits patch live with the Model preserved" and which edit kinds force a restart are not measured (the restart classes are upstream-reported only). This is reachable work now that the runner builds, not an external blocker. Also fix the stale sentence in `docs/relax-edit-loop-evaluation.md` that says "None ran; every row names its blocking fact" above the measured target table before citing that doc as closeout evidence. |
| #41 typst preview epic | `b82d96c`, `95cdd59`, `a0b595b`, `8df2d42`, `984e630`. Its task list has every sub-issue checked except #47 and #48; both are close-ready in this audit. | Contingent only: tick the #47/#48 boxes and close them. There is no independent code or evidence gap left in the epic. |

### Narrowed browser blockers

`4001799` adds `tools/provision-chrome-for-testing.sh`, which pins Chrome for
Testing `149.0.7827.53` by archive SHA-256
`0207382e…` and binary SHA-256 `aece0caa…`, extracts into a scratch directory,
verifies both digests, and writes a `chromium` wrapper when
`CHROME_FOR_TESTING_LIBRARY_PATH` is supplied. This removes "the pinned browser
cannot be obtained" as the blocker, but not the evidence gap: the script was
not exercised in this audit and no mounted fixture or receipt was added. The
status of #5, #13, #14, #16–#26 and #35 is unchanged; their remaining work is
now "run the existing harness and missing mounted fixtures against the
provisioned `149.0.7827.53` binary and record receipts". #13 and #35 still need
their mounted fixtures in addition to the browser identity.

### Unchanged

#28 and #31–#34 keep their splat gaps from the Wave 6 table. #27 is closed; its
checked `terminal-integrity` receipt still reports `ghostty_vt=unavailable`, so
the Wave 11 out-of-tree libghostty receipt does not change that checked rail.
The Wave 11 check-parity commits change how checks are recorded, not any issue
acceptance item.

### Wave 12 update: checked libghostty-vt oracle path

The Wave 11 out-of-tree receipt was the only libghostty-backed evidence. The
Wave 12 change adds the oracle to the repository as an opt-in dev rail
(implementation checkpoint `b72a657`; prerequisite follow-up `3e51ac1`):

- `tools/host-portability-terminal-smoke` pins `libghostty-vt = "=0.2.2"` and
  `libghostty-vt-sys 0.2.2` exactly behind `default = []` and the
  `ghostty-vt`/`ghostty-typst-oracle` features.
- `src/ghostty.rs` adapts the real `Terminal`, `RenderState`, `KittyGraphics`,
  and `build_info` APIs; `ghostty_vt_oracle()` returns that backend only under
  the feature and remains fail-closed otherwise.
- `src/bin/kitty-ghostty-oracle.rs` runs the Kitty cases (11 in Wave 12, 13
  after Wave 13's real-PTY, shell and resize additions) and
  `src/bin/typst-ghostty-oracle.rs` runs the two-page typst page-change case.
- `tools/check-ghostty-oracle.sh policy` checks the dependency, lock checksums,
  feature gating, root-workspace exclusion, receipt, and malformed seeds;
  `runtime` builds with Zig `0.15.2` and compares
  `docs/generated/libghostty-oracle/checked.txt`.
- `nix develop .#ghostty-oracle` supplies the pinned Zig without enabling the
  oracle in any default build.

The Wave 12 checked run reported `kitty.cases=11`, `kitty.pass=11`,
`kitty.fail=0`, `kitty.pty_capture=pass`, and `typst.result=pass`; Wave 13
regenerated the receipt with 13 cases and the real-PTY, shell and resize
facts recorded in the section below. The receipt pins the crate and sys
checksums, Ghostty `a887df42`, Zig `0.15.2`, the generated `ghostty/vt.h`, and
the normalized exported-symbol surface. The public crate does not expose the
reference oracle's source-format/chunk counters, so the adapter documents
decoded-format and zero-counter limitations rather than claiming parity.

This closes the Wave 11 "not added to the repository" gap for #36 and provides
the real-library hook requested by #37, #47, and #48. It does not change the
default `terminal-integrity` receipt, which still records the reference oracle
with `ghostty_vt=unavailable`. #40 remains a separate unmeasured Relax
execution gap.

## Addendum: 2026-12-07 Wave 12 re-audit at `23e2217`

Re-audited the open issues affected by Wave 12 against main
`23e22171ec8589b2880f90237d8532246c499be3`. This is a static
source/test/doc audit: no test suite, build, PTY run, browser run, or GitHub
action was executed, and no GitHub issue was closed, commented on, labelled,
or edited. The Wave 11 addendum and the Wave 12 oracle note above remain the
historical record; this section supersedes their open-issue status
statements.

Wave 12 commits reviewed: `4d72774` (checked dev-only libghostty-vt oracle),
`a64007b` (`sha256sum` prerequisite), `2760c1d` (audit checkpoint citation),
`cf659bc` (Relax live-edit receipt), `2a6a5fe`, `264b97d` and `67e4e61`
(Chrome for Testing receipt binding and harness activation/package-source
alignment), `7fbd18a` (committed searchable select), `023033b` (a missing
build global stays unverified), `4a4ddcc` (Iced showcase renderer
vocabulary), `7dcdc35` (fleet wasm browser receipts ingested), and `23e2217`
(closeout link).

GitHub reports **22 open issues** at `23e2217`: #5, #13, #14, #16–#26, #28,
#31–#36, and #40. #37, #41, #47 and #48 were closed after the Wave 11
addendum; the Wave 6 close-ready rows remain closed.

| Status | Count | Issues |
| --- | ---: | --- |
| Close-ready | 0 | none |
| Keep-open, reachable evidence work | 21 | #5, #13, #14, #16, #18–#26, #28, #31–#36, #40 |
| Keep-open, downstream Kiln gate | 1 | #17 |
| Blocked on an external artifact | 0 | none |

No issue is newly close-ready. Wave 12 removed the "pinned Chromium cannot be
obtained" blocker and added a real checked libghostty path, but the two
candidate issues still miss a named acceptance item, and no browser issue has
its component fixture. The browser-runtime class is therefore no longer
externally blocked; its remaining work is in-repository fixture and receipt
work.

### Close-ready

None.

### Wave 13 update: #36 is close-ready with libghostty-backed PTY and resize read-back

Wave 13 status: **1 close-ready (#36)**, **20 keep-open with reachable
evidence work**, **1 keep-open with a downstream Kiln gate**, **0 blocked on
an external artifact**.

The Wave 12 oracle is real, checked, and pinned. The tools manifest
(`tools/host-portability-terminal-smoke/Cargo.toml`) pins `libghostty-vt`
exactly at `=0.2.2` behind `default = []`, `ghostty-vt` and
`ghostty-typst-oracle`; `src/ghostty.rs` adapts `Terminal`, `RenderState`,
`KittyGraphics` and `build_info`; `kitty-ghostty-oracle.rs` defines 13 named
cases and `typst-ghostty-oracle.rs` runs the two-page typst page-change case.
Wave 13 (`cce31cf` plus the gate update) makes `PtySession` generic over
`TerminalStateOracle`, selects `GhosttyTerminal` for the real-PTY cases, adds
`CellReadback` with stale-viewport detection, and adds the resize and
Subwayrat terminal-shell cases.
`docs/generated/libghostty-oracle/checked.txt` now records
`kitty.cases=13`, `kitty.pass=13`, `kitty.fail=0`,
`kitty.pty_oracle=libghostty-vt-0.2.2`, `kitty.pty_images=1`,
`kitty.pty_placement=0,0;4x2`, `kitty.pty_responses=0`,
`kitty.shell_pty=rat-starter`, `kitty.shell_initial=40x12`,
`kitty.shell_resized=60x20`, `kitty.shell_stale=yes`,
`kitty.resize_readback=20x4,40x8`, `kitty.resize_stale=yes`, and
`typst.result=pass`, with the crate/sys checksums, Ghostty `a887df42`, Zig
`0.15.2`, header hash and 965-symbol surface. `tools/check-ghostty-oracle.sh
policy|runtime`, `nix develop .#ghostty-oracle`, and
`docs/libghostty-vt-oracle-provisioning.md` record the dependency audit,
devshell and default-build exclusion.

The issue's acceptance sketch is met:

| Acceptance item | State after Wave 13 |
| --- | --- |
| Checked fixture corpus with expected terminal state | Present. The 13 cases and their image/placement/response/resize expectations are in `tools/host-portability-terminal-smoke/src/bin/kitty-ghostty-oracle.rs`; `checked.txt` records the aggregate 13/13/0 result. |
| Oracle-backed assertions on image count, placement rectangle and response bytes through the real PTY | Present. `pty-transmit` spawns a PTY child through `PtySession::spawn_with_oracle` with `GhosttyTerminal` and asserts one image id 42, placement cell rectangle `0,0;4x2`, and zero response bytes from the library snapshot. `pty-subwayrat-shell` spawns the real `rat-starter` terminal shell at 40x12, reads back its alternate-screen cells through `GhosttyTerminal`, resizes it to 60x20, and proves the pre-resize read-back stale. |
| Cell read-back reusable by #27 scenarios | Present. `CellReadback` captures visible lines, scrollback, dimensions, cursor, alternate-screen flag, image/placement counts and a stable fingerprint; `TerminalStateOracle::resize` plus `read_back_is_stale` cover resize, redraw, stream updates, and image lifecycle changes. The `resize-readback` case exercises 20x4 to 40x8 with scrollback and a later streamed line. |
| Dependency audit recorded | Present. `docs/libghostty-vt-oracle-provisioning.md` records crate/sys digests, Ghostty commit, Zig `0.15.2`, MSRV 1.90, the `ReleaseFast`/`baseline` build, the devshell and the root-workspace exclusion; the policy gate asserts each pin. |
| Evidence states coverage and non-claims | Present. `docs/terminal-image-content-boundary.md` and the provisioning doc state the decoded-format/zero-counter limitations, the fact that `rat-starter` emits no Kitty images, and disclaim visual correctness, non-oracle terminals, tmux and cross-platform support. |

The checked runtime was rerun with Zig `0.15.2` and passed
`kitty=13/13`, `pty=libghostty`, `resize=pass` and `typst=pass`; the policy
gate validates the regenerated receipt and rejects malformed pass, typst,
shell-stale, path and checksum seeds. The default tools build still compiles
the reference oracle only, `ghostty_vt_oracle()` still fails closed without
the feature, and the maintained `terminal-integrity` receipt is unchanged.
This closes #36's remaining acceptance without a visual-correctness,
accessibility, or non-Ghostty-emulator claim.

### #40 narrowed but not close-ready

Wave 12 adds a measured live-edit receipt.
`docs/generated/relax-evaluation/live-edit.txt` records `target=rat-starter`,
`target.pre_edit=Count: 3`,
`target.post_edit=Tally: 4`, `target.state_preserved=yes`,
`target.restart_observed=no`, a 92.2 ms function-body patch, restart-required
struct-field and added-`macro_rules!` classes, and live patches for used-import,
import-split, trait-default-method and function-signature edits.
`docs/generated/relax-evaluation/execution.txt` and `targets.tsv` cover all
three requested targets' execution/failure behavior, and `decision.txt`
records `decision=no-go`, `blocker=none`, `execution=measured` and
`release_ci_impact=none`. `tools/check-relax-evaluation.sh` verifies the
receipts and rejects any Relax entry into the build or CI graph.

The evaluation is not complete against its own receipt:

- `decision.txt` records
  `state_preservation=rat-starter-measured;rat-showcase-unmeasured;iced-showcase-unmeasured`.
- `live-edit.txt` records `gap.rat-showcase=... /tmp ENOSPC ... state not
  measured`, `gap.iced-showcase=... no live-edit or state-preservation test
  was run in wave 12`, and
  `gap.live_edit_classes_unmeasured=enum-layout,static-const,derive-attribute-change,proc-macro-definition,iced-and-rat-showcase-state`.
- The final line says the two targets remain unmeasured.

The issue asks whether function-body edits patch live with the Model preserved
across `rat-starter`, `rat-showcase` and `iced-showcase`, and which edit kinds
force a restart. Two of the three targets and five edit classes remain
unmeasured. The no-go decision is recorded, but the evaluation cells are not
all present. Remaining work: rerun the rat-showcase live edit with disk
headroom, measure iced-showcase state preservation on a host with the required
X11 libraries, and measure or explicitly scope out the five named classes.

### Browser and mounted-component issues

The Wave 12 accessibility receipt now proves the pinned runtime.
`docs/generated/accessibility/browser-runtime-receipt.json` records
`body.browser.package_source=chrome-for-testing`,
`product=Chrome/149.0.7827.53`, `protocol_version=1.3`, and passing
`mounted_tabs` (`tabs.horizontal-manual.v1`, selected/focused
`tab.history`, cleanup/remount pass), `mounted_table_edit`
(`table-edit.enter-escape-blur-composition.v1`, commit count 2, Escape cancel
and composition pass), `mounted_knowledge_graph`
(`knowledge-graph.keyboard-pointer.v1`, selected `third`, two activation
intents, zero authorized effects) and `mounted_listbox`
(`listbox.keyboard-pointer-blur-composition.v1`, final `Gamma`, callback count
2). `docs/generated/headless/mounted-tabs-subwayrat-pty-receipt.txt` records
the native PTY tabs receipt, and
`docs/generated/arlan-vault/browser-runtime-receipt.json` plus
`terminal-runtime-receipt.txt` record the 39-fixture Arlan mounted receipts
with `Chrome/149.0.7827.53` and `cleanup=pass`.

This is runtime-path evidence, not issue evidence. None of these fixtures
mounts the components required by the open issues, so none of #5, #13, #14,
#16–#26 or #35 becomes close-ready:

| Issue | Mounted evidence still absent |
| --- | --- |
| #5 modal focus | A modal dialog scenario in the mounted harness with initial focus move, Tab/Shift+Tab trap, Escape close plus focus return, background-key isolation, and Meteorite assertions on `aria-modal`/trap/return. The harness has no modal scenario; `ratcore/src/headless/mounted.rs` remains tabs-only. |
| #13 render progress | A mounted render-progress fixture covering actual image updates, keyboard access, accessible progress/status descriptions and responsive layout. No render-progress scenario exists in `tools/browser-accessibility-harness`. |
| #14 story comparison | Mounted checks for two independent panes (pointer/keyboard, per-pane reset, DOM/ID/focus independence, narrow layout, cleanup) and cold-mount/accepted-interaction one-versus-two-pane timing. No comparison scenario exists. |
| #16 theme isolation | A mounted context-only/scoped computed-style and geometry fixture, including host-root preservation and two-instance isolation. No theme scenario exists. |
| #17 engineering recipes | A mounted cohort check for square geometry, flat surfaces, hard shadows and technical labels, plus Kiln #66's zero-unexplained-difference gate. No recipe scenario exists; the Kiln gate is downstream. |
| #18 rich icons/status | A mounted fixture for SVG structure, dimensions, inherited colour, status text and accessible names. No icon/status scenario exists. |
| #19 rich display table | A mounted `met_widgets::DataTable` fixture for rich cells/groups, classes and structure, header associations, geometry, selection, callbacks, empty and long content. The `mounted_table_edit` receipt is `met-table` edit sessions, not this component. |
| #20 navigation rail | Mounted compact/expanded/pinned/drawer checks for Escape/backdrop, focus restoration, independent instances and modified-click links. No navigation-rail scenario exists. |
| #21 code viewer | Mounted wrap/focus/scroll continuity, pointer/keyboard range selection and application-owned styling. No code-viewer scenario exists. |
| #22 diff view | Mounted selection equivalence, focus/scroll continuity, annotation controls and application-owned styling. No diff-view scenario exists. |
| #23 log view | Mounted controlled updates, cleanup, selection/copy and styled layout. No log-view scenario exists. |
| #24 dependency graph | Mounted linear/branching/merging/disconnected/empty DAG fixtures, list-mode markers, narrow/dark/reduced-motion/long-label layouts and stale-selection behavior. The knowledge-graph receipt mounts a different document-identity projection. |
| #25 board selection | Mounted empty/bounded/long-label/pending/narrow/keyboard fixtures and drag/drop parity. No board scenario exists. |
| #26 fact/record/activity/peek | Mounted loading/empty/partial/error/redacted/nested/long-content fixtures in narrow/light/dark, including late-result rejection. No record-view scenario exists. |
| #35 on-twos motion | Mounted default-off/opt-in motion-story pixels, pose counts and layout. `met-showcase/src/motion.rs` and `docs/motion-twos.md` exist, but no mounted motion scenario or receipt does. |

The `met-showcase` fix `023033b` keeps a missing build global unverified; it
strengthens #14's identity rule but does not add the mounted comparison
scenario. `7fbd18a` fixes a committed `SearchableSelect` staying open; it is a
component-state fix, not an open-issue acceptance item.

### CI and ingest

`7dcdc35` ingests fleet run 47956963532 on `caefaf0`: 9 exact wasm32 receipts
accepted, 0 dropped. `docs/generated/host-portability-matrix/receipt.txt` now
records `source_hash=6b8dda8f30419425dcd5b6b346966b09a42340eb`,
`supported_cells=2`, `required_cells=19`, `verdict=BLOCKED`. The
`meteorite-showcase-web`, `meteorite-web` and `ratzilla-web` browser-runtime
cells are `failed` with `command-non-passing`; `reusable-subwayrat` compile is
also failed. No open GitHub issue tracks this ingest. The
`automate-portability-ci-and-unblock-iced-upstream` tasks (`fleet_runners`,
`fleet_runners.scenario`, `fork_audit`, `tracking_decision`,
`tracking_decision.scenario`, `portability_ci.ingest`) remain unchecked in
`docs/cairn-closeout.md`. The ingest therefore closes no issue, and the failed
browser-runtime cells cannot be cited as mounted-browser acceptance.

### Unchanged

#28 and #31–#34 keep their Wave 6 splat gaps. #28 remains the tracking issue;
#31 still lacks the opt-in wgpu 27 shader widget, the iced-showcase mount,
device-loss/resize handling and the 1M frame receipt; #32 still lacks the
worker-sort main-thread timing, mounted context-loss/restore, wasm bundle-size
and desktop/mobile fallback evidence; #33 still lacks GPU radix sort, CPU/GPU
SH tolerance goldens, a SOG loader and the 5M-splat frame budget; #34 still
lacks the GPU soft-triangle pipelines, per-backend opaque-mesh receipts and
2M-triangle frame receipts. Wave 12 touched none of them.

## Addendum: 2026-12-07 Wave 13 re-audit at `1ad62724`

Wave 13 adds the combined mounted-browser receipt
`docs/generated/accessibility/browser-runtime-receipt.json` with 18 mounted
keys: `mounted_tabs`, `mounted_knowledge_graph`, `mounted_listbox`,
`mounted_table_edit`, `mounted_motion`, `mounted_navigation_rail`,
`mounted_dependency_graph`, `mounted_board`, `mounted_rich_icon`,
`mounted_data_table`, `mounted_record_views`, `mounted_render_progress`,
`mounted_story_comparison`, `mounted_theme_scope`, `mounted_code_view`,
`mounted_diff_view`, `mounted_log_view`, and `mounted_modal`. Two harness runs
are byte-identical (33,161 bytes), and
`tools/check-browser-accessibility-runtime.sh` passes end to end, including
the pinned `Chrome/149.0.7827.53` identity, manifest/matrix validation,
stale-manifest and missing-browser refusal, and the receipt privacy scan.
Focused tests at this tree: `met-widgets` 296, `met-showcase` 85, `met-overlay`
32, `met-layout` 17, `met-core` 27, `ratcore` 649 plus integration suites,
`iced-widgets` 162, `rats-xtask` 23+26+8, and `rats-verify` 252 plus the moved
test-name rail. `cargo xtask check browser-accessibility-runtime hygiene
headless-components mounted-tabs-policy backend-neutral-input iced-showcase
ratcore host-portability host-portability-matrix-policy showcase-coverage`
passes; the matrix aggregate remains `BLOCKED supported=0/19` because the
cells are stale, not because the policy is invalid.

### Close-ready after Wave 13

| Issue | Wave 13 evidence |
| --- | --- |
| #5 modal focus | `mounted_modal` (`dialog.modal-focus-isolation.v1`) proves `role=dialog`, `aria-modal=true`, name/description, initial focus, Tab/Shift+Tab wrap, Escape close, focus return, background key/click isolation, backdrop close, sibling isolation, remount, and a named enabled dismiss; `met-overlay` 32 tests and the Iced non-claim test pin the wrapper contract. |
| #13 render progress | `mounted_render_progress` (`render-progress.out-of-order-replay-retention.v1`) proves the painted union, duplicate/stale/replay/retention-gap/unavailable-artifact/completion/cancel distinctions, keyboard activation, narrow layout, and intent-only effects over the already-complete reducer suite. |
| #14 story comparison | `mounted_story_comparison` (`story-comparison.two-pane-revision-reset.v1`) proves two distinct supplied identities, per-pane reset/isolation, no colliding DOM/accessibility IDs, keyboard reachability, narrow layout, cleanup, and observed one-vs-two-pane timing with browser identity. |
| #16 theme ownership | `mounted_theme_scope` (`theme-scope.context-scope-external-portal.v1`) proves zero context-only style nodes, host root/computed-style/geometry preservation, scoped and two-instance variable isolation, external stylesheet/CSP path, dynamic delivery, lifecycle without duplicate callbacks, and portal scope; `docs/theme-context.md` records the contract and non-claims. |
| #18 rich icons/status | `mounted_rich_icon` proves multi-shape SVG geometry, inherited colour, decorative/labelled naming, caller status text/icon/tone independence, unsupported-status non-classification, and deterministic incomplete/absent fallbacks. |
| #19 rich display table | `mounted_data_table` proves rich headers/cells, group spans, header associations, row-number columns, diagnostics, same-node replacement/reorder identity, row vs nested link/button/Enter/Space separation, modified-click/copy-link, wide/narrow layout, and empty/long content. |
| #20 navigation rail | `mounted_navigation_rail` proves compact icons, focus/hover expansion, pin precedence, controlled-prop behavior, rail/drawer selection, zero duplicate links/hidden targets, Escape/backdrop close, focus restore, independent instances, href/current, modified-click, copy-link, back/forward, long-label ellipsis, reduced motion, and wide/narrow. |
| #21 code viewer | `mounted_code_view` proves exact text rejoin across tabs/empty/combining/astral/final-newline, malformed/overlapping/out-of-range/reversed span fallback, wrap isolation, pointer/keyboard range intents, caller-owned acceptance, generation replacement with focus/scroll preservation, stale rejection, and empty/binary/truncated/long states. |
| #22 diff view | `mounted_diff_view` proves exact supplied coordinates/paths, added/deleted/renamed/empty/no-final-newline/long/Unicode/binary/truncated/unavailable states, unified/split coordinate equivalence, annotation-only requests, and stale-generation rejection. |
| #23 log view | `mounted_log_view` proves chunk boundaries without invented/dropped newlines or split scalars, long lines, empty/complete states, inert HTML/ANSI, search marks, follow/scroll-away/resume, source gap, retention drop, selection/copy, lifecycle replacement, and late-update rejection. |
| #24 dependency graph | `mounted_dependency_graph` proves linear/branching/merging/disconnected/empty layouts, unavailable/duplicate/dangling/cycle/bounds diagnostics with list fallback, identity retention, relationship inspection, keyboard/pointer intent parity, selected-node removal, stale-gesture rejection, and narrow/dark/reduced-motion/long-label states. |
| #25 board selection | `mounted_board` proves selection retention across reorder/filter/removal, pointer/keyboard/drag destination parity, no membership change before acceptance, disabled/display-only reasons, Escape/cancel/reject/unmount clearing, snapshot-change rejection, range/embedded-control/IME coexistence, and empty/pending/unknown/long/narrow/keyboard-only states. |
| #26 fact/record/activity/peek | `mounted_record_views` proves distinguishable empty/zero/false/missing/redacted/unavailable states, label/value relationships, disclosure/copy/navigation intents, bounds/truncation, unknown totals, list/peek equivalence, late prior-subject rejection, and narrow/light/dark presentations. |
| #35 on-twos motion | The existing checked motion note, eight default-off stories, 12 fps pose budgets, reduced-motion path and isolation tests already met the issue; `mounted_motion` adds encoded-frame hashes for 8 stories × 2 directions × 3 treatments, with stable holds and no treatment leak. |
| #36 libghostty oracle | `tools/check-ghostty-oracle.sh runtime` now reports `kitty.cases=13`, `kitty.pty_oracle=libghostty-vt-0.2.2`, PTY image/placement/response facts, a real `rat-starter` shell PTY at 40×12 resized to 60×20 with stale-cell detection, and a 20×4→40×8 resize readback; the checked receipt is regenerated and the default build still excludes libghostty. |
| #40 Relax evaluation | `docs/generated/relax-evaluation` now measures state preservation on `rat-starter`, `rat-showcase`, and `iced-showcase`; enum-layout requires a restart, static-const/derive/function-body/used-import/import-split/trait-default-method/signature patches run live, proc-macro expansion is recorded as not applied live, and the decision remains `no-go` with no build/CI impact. |

### Remaining open issues

- #17 engineering recipes: the Kiln #66 zero-unexplained-difference adoption gate
  is still downstream and external.
- #28 Gaussian splat tracking remains the epic; its Wave 13 child work is
  partial until the splat lane closes #31–#34.
- #31–#34 keep the splat bullets that need measured GPU backends, browser
  context loss, GPU SH parity, SOG integration, 5M-splat budgets, and
  per-backend triangle receipts.

The combined run also found a real production defect: with the Meteorite
stylesheet present, a long `.met-nav-rail-label` overflowed the pinned rail.
`rich_components.css` now truncates the label with an ellipsis and lets the
item shrink; the mounted long-label scenario pins it.

## Addendum: 2026-12-08 Wave 14 continuation

Wave 14 adds two more native parity rails
(`editor-document-view-evaluation`, `component-inspection-evaluation`), the
final Wave 14 host-portability refresh and publication dry-run, six Meteorite
Chromium core-ten cells, the standalone Ratzilla exact-Chromium workbench cell,
and the splat measurement/browser receipts. `ratcore_publication.package` is
checked; the closeout ledger is 119 of 137 with 18 remaining.

### Splat issues remain open with measured results

- **#32**: `docs/generated/splat/browser-runtime-receipt.json` records
  `webgl2=true`, the Canvas 2D fallback, keyboard orbit/zoom, worker order
  parity (`worker_orders=25`, `cpu_orders=0`), zero listener delta, clean
  unmount, and a wasm delta. The issue's one-frame main-thread criterion is
  **not met**: the 1M fixture reports `frame_gap_p95_ms=200` and
  `frame_gap_max_ms=500`. The receipt records the failure rather than
  overclaiming.
- **#31**: the opt-in wgpu 27 pipelines and GPU sort are implemented and
  measured on RADV STRIX_HALO (Gaussian/mesh/soft-triangle MAE, SH 0–3 parity,
  GPU sort order, resize/device loss). The windowed Iced run is blocked by a
  64-bit `libXi` load failure, and the 1M frame-time receipt is still open.
- **#33**: GPU sort is now a stable four-pass 4-bit LSD radix sort over the
  16-bit depth key, selectable with the bitonic and CPU fallbacks. Order parity
  against `splat_core::radix_sort` is measured on tie-heavy 200/210-element
  fixtures, 1M Gaussian fixture keys, a 1M `index % 37` tie fixture and a
  5M-key fixture on RADV. SH parity and SOG loading are measured. The 5M
  LOD/culling selection and LOD-frame CPU costs, including the budget overage,
  are recorded in the benchmark receipt; a 5M GPU-rasterized frame budget is
  still open.
- **#34**: CPU opaque/soft-triangle raster and 2M-triangle timings are present;
  the scene-licence note, GPU soft-triangle pipelines, per-backend opaque
  receipts, and soft-triangle frame-time receipt remain open.

### Core-ten and workbench

- Meteorite Chromium mounted cells are now complete for Tabs, Dialog/Sheet,
  Menu/ContextMenu/Popover, CommandPalette, and Tree; the receipt has 21
  mounted keys and the family table has 6 complete cells of 30. DataGrid
  windowed materialization, Docking, Notifications, and Date/Time remain
  partial with named blockers.
- `ratzilla-exact-chromium`, `meteorite-exact-chromium`, and
  `portal-exact-chromium-keyboard-tree` all pass with deterministic
  exact-Chromium receipts. The embedded cells run the vendored Ratzilla 0.3.1
  lockstep patch (`vendor/ratzilla/PATCH.md`): `DomBackend::size` now measures
  the host before `Terminal::draw` resizes its buffer, so the 203×55 window
  estimate can no longer overrun a 93×28 grid at `backend/dom.rs:321`. The
  bounded facts record `backend_size=93x28` with 28 grid rows, 93 columns, and
  2604 cells. `workbench_demo.portal.scenario` is checked.

## Addendum: 2026-12-08 Wave 16

Wave 16 closes the windowed and triangle-specific splat evidence:

- **#31 is close-ready.** Both window paths have checked receipts from
  `tools/run-iced-gpu-smoke.sh`: Wayland (niri) 76 real GPU draws, p50
  129,699 µs / p95 233,348 µs; X11 (XWayland + xdotool) 82 draws, p50
  73,754 µs / p95 152,057 µs. Both select RADV STRIX_HALO, pack 1,000,000
  Gaussians, accept orbit and zoom, observe the ordered 700×520 then 900×650
  resizes, and complete the fresh-device drill with 1782 covered pixels. The
  resize observations now require the restored size after the small size.
- **#34 is close-ready for its triangle-specific acceptance.** The scene
  licence/provenance note is checked by a fixture walk; the GLSL soft-triangle
  window and mesh colours are implemented; iced GPU offscreen receipts record
  2M opaque and 64k soft-triangle frame times (1,266/1,353 µs and
  1,439/1,606 µs on RADV); the WebGL2 mesh/soft canvases have checked browser
  facts and Canvas 2D fallbacks. The remaining cells are shared infrastructure
  tracked by #30 (live terminal protocol emission) and #31 (windowed swapchain),
  and the browser path is WebGL2 rather than WebGL1-only.
- **#32’s one-frame failure is fixed.** The 1M timing page now mounts only the
  1M canvas (`splat_only=1m`); the merged receipt reports 60/60 60 Hz gaps,
  p95/max 15 ms, 16 ms frame/uniform/upload/delivery buckets, zero
  main-thread key work, and a 100 ms worker sort off-thread. The remaining #32
  bullet is desktop/mobile shell fallback evidence, not the frame budget.

Core-ten mounted coverage is 20 complete / 30 cells (6 new Iced families; PTY
and Chromium cells from Waves 15–16). Parity is 25 pass / 13 unverified after
terminal-image, text-selection, and consumer-test-kit ports. Host-portability
is 4 supported / 19: the Wave 16 Wayland smoke failed a post-interaction frame
callback in this session while X11 passed; the receipt records the failure, and
the policy and publication dry-run still pass. Cairn remains 120/137 with 17
remaining.
