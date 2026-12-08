#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd -P)"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target/browser-accessibility-runtime}"
BROWSER="${METEORITE_ACCESSIBILITY_BROWSER:-chromium}"
FIXTURE="$ROOT/meteorite/crates/met-accessibility-runtime-fixture"
DIST="$TARGET/fixture/dx/met-accessibility-runtime-fixture/debug/web/public"
MANIFEST="$ROOT/docs/generated/accessibility/browser-semantic-manifest.json"
MATRIX="$ROOT/docs/generated/accessibility/browser-capability-matrix.tsv"
RECEIPT="$ROOT/docs/generated/accessibility/browser-runtime-receipt.json"
HARNESS="$ROOT/tools/browser-accessibility-harness/Cargo.toml"
TMP="$TARGET/runtime-check"
mkdir -p "$TMP"

cargo run -q -p met-widgets --example browser_accessibility_manifest > "$TMP/manifest.json"
cmp "$MANIFEST" "$TMP/manifest.json"

cargo run --quiet --manifest-path "$HARNESS" --bin browser-accessibility-harness -- --self-test
(
  cd "$FIXTURE"
  CARGO_TARGET_DIR="$TARGET/fixture" dx build --platform web
)

run_harness() {
  local manifest="$1"
  local output="$2"
  cargo run --quiet --manifest-path "$HARNESS" --bin browser-accessibility-harness -- \
    "$DIST" "$BROWSER" "$manifest" "$MATRIX" "$output"
}

rm -f "$TMP/receipt-one.json" "$TMP/receipt-two.json"
run_harness "$MANIFEST" "$TMP/receipt-one.json"
run_harness "$MANIFEST" "$TMP/receipt-two.json"
cmp "$TMP/receipt-one.json" "$TMP/receipt-two.json"
cmp "$RECEIPT" "$TMP/receipt-one.json"
jq -e '
  .body.mounted_knowledge_graph.schema == "rats.mounted-knowledge-graph.browser.v1"
  and .body.mounted_knowledge_graph.scenario == "knowledge-graph.keyboard-pointer.v1"
  and .body.mounted_knowledge_graph.target == "meteorite.chromium-linux"
  and .body.mounted_knowledge_graph.keyboard_selection == "pass"
  and .body.mounted_knowledge_graph.keyboard_activation == "pass"
  and .body.mounted_knowledge_graph.pointer_selection == "pass"
  and .body.mounted_knowledge_graph.pointer_activation == "pass"
  and .body.mounted_knowledge_graph.rejected_input_preserved == "pass"
  and .body.mounted_knowledge_graph.authorized_effects == 0
  and .body.mounted_knowledge_graph.node_count == 3
  and .body.mounted_knowledge_graph.edge_count == 2
  and .body.mounted_listbox.schema == "rats.listbox.browser.v1"
  and .body.mounted_listbox.scenario == "listbox.keyboard-pointer-blur-composition.v1"
  and .body.mounted_listbox.target == "meteorite.chromium-linux"
  and .body.mounted_listbox.keyboard == "pass"
  and .body.mounted_listbox.pointer == "pass"
  and .body.mounted_listbox.escape == "pass"
  and .body.mounted_listbox.blur == "pass"
  and .body.mounted_listbox.composition == "pass"
  and .body.mounted_listbox.semantic_roles == "pass"
  and .body.mounted_listbox.final_value == "Gamma"
  and .body.mounted_listbox.callback_count == 2
  and .body.mounted_table_edit.schema == "rats.table-edit-session.browser.v1"
  and .body.mounted_table_edit.scenario == "table-edit.enter-escape-blur-composition.v1"
  and .body.mounted_table_edit.target == "meteorite.chromium-linux"
  and .body.mounted_table_edit.enter_commit == "pass"
  and .body.mounted_table_edit.escape_cancel == "pass"
  and .body.mounted_table_edit.blur_single_commit == "pass"
  and .body.mounted_table_edit.composition_boundary == "pass"
  and .body.mounted_table_edit.proposal_before_callback == "pass"
  and .body.mounted_table_edit.caller_authority_effects == 0
  and .body.mounted_render_progress.schema == "rats.render-progress.browser.v1"
  and .body.mounted_render_progress.scenario == "render-progress.out-of-order-replay-retention.v1"
  and .body.mounted_render_progress.target == "meteorite.chromium-linux"
  and .body.mounted_render_progress.painted_union == 28800
  and .body.mounted_render_progress.total_pixels == 57600
  and .body.mounted_render_progress.region_buffers == 2
  and .body.mounted_render_progress.duplicate_delivery == "pass"
  and .body.mounted_render_progress.stale_generation == "pass"
  and .body.mounted_render_progress.snapshot_watermark_replay == "pass"
  and .body.mounted_render_progress.retention_gap == "pass"
  and .body.mounted_render_progress.artifact_unavailable == "pass"
  and .body.mounted_render_progress.completion_distinct == "pass"
  and .body.mounted_render_progress.keyboard_activation == "pass"
  and .body.mounted_render_progress.narrow_layout == "pass"
  and .body.mounted_render_progress.intent_effects == "count-only"
  and .body.mounted_story_comparison.schema == "rats.story-comparison.browser.v1"
  and .body.mounted_story_comparison.scenario == "story-comparison.two-pane-revision-reset.v1"
  and .body.mounted_story_comparison.target == "meteorite.chromium-linux"
  and .body.mounted_story_comparison.pane_count == 2
  and .body.mounted_story_comparison.identity_verified == "pass"
  and .body.mounted_story_comparison.identity_distinct == "pass"
  and .body.mounted_story_comparison.pane_isolation == "pass"
  and .body.mounted_story_comparison.pane_reset == "pass"
  and .body.mounted_story_comparison.duplicate_story_dom_ids == "pass"
  and .body.mounted_story_comparison.accessibility_references == "pass"
  and .body.mounted_story_comparison.keyboard_panes == "pass"
  and .body.mounted_story_comparison.unsupported_explicit == "pass"
  and .body.mounted_story_comparison.failed_explicit == "pass"
  and .body.mounted_story_comparison.unavailable_explicit == "pass"
  and .body.mounted_story_comparison.narrow_layout == "pass"
  and .body.mounted_story_comparison.cleanup == "pass"
  and (.body.mounted_story_comparison.browser.product | startswith("Chrome/"))
  and (.body.mounted_story_comparison.browser.protocol_version | length > 0)
  and .body.mounted_story_comparison.timing_class == "observed-browser-automation-timing"
  and .body.mounted_story_comparison.not_gpu_cost == true
  and .body.mounted_story_comparison.not_physical_input_latency == true
  and .body.mounted_theme_scope.schema == "rats.theme-scope.browser.v1"
  and .body.mounted_theme_scope.scenario == "theme-scope.context-scope-external-portal.v1"
  and .body.mounted_theme_scope.target == "meteorite.chromium-linux"
  and .body.mounted_theme_scope.context_only_style_nodes == 0
  and .body.mounted_theme_scope.context_only_layout_wrapper == "absent"
  and .body.mounted_theme_scope.host_root_unchanged == "pass"
  and .body.mounted_theme_scope.scoped_variables == "pass"
  and .body.mounted_theme_scope.two_instance_isolation == "pass"
  and .body.mounted_theme_scope.variant_rule_isolation == "pass"
  and .body.mounted_theme_scope.standard_provider == "pass"
  and .body.mounted_theme_scope.external_stylesheet_policy == "pass"
  and .body.mounted_theme_scope.dynamic_theme_delivery == "pass"
  and .body.mounted_theme_scope.provider_lifecycle == "pass"
  and .body.mounted_theme_scope.duplicate_callbacks == 0
  and .body.mounted_theme_scope.style_node_count == 6
  and .body.mounted_theme_scope.portal_scope == "pass"
  and .body.mounted_theme_scope.important_neutralizer_required == false
' "$RECEIPT" >/dev/null

jq -e '
  .body.mounted_rich_icon.schema == "rats.rich-icon.browser.v1"
  and .body.mounted_rich_icon.scenario == "rich-icon.multi-shape-status.v1"
  and .body.mounted_rich_icon.target == "meteorite.chromium-linux"
  and .body.mounted_rich_icon.shape_count == 3
  and .body.mounted_rich_icon.geometry == "pass"
  and .body.mounted_rich_icon.inherited_colour == "pass"
  and .body.mounted_rich_icon.accessible_label == "pass"
  and .body.mounted_rich_icon.decorative_naming_excluded == "pass"
  and .body.mounted_rich_icon.control_name_unique == "pass"
  and .body.mounted_rich_icon.status_text_icon_tone_independent == "pass"
  and .body.mounted_rich_icon.unsupported_status_unclassified == "pass"
  and .body.mounted_rich_icon.incomplete_fallback_diagnosed == "pass"
  and .body.mounted_rich_icon.absent_fallback_deterministic == "pass"
  and .body.mounted_rich_icon.diagnostic_count == 2
  and .body.mounted_rich_icon.authorized_effects == 0
' "$RECEIPT" >/dev/null

jq -e '
  .body.mounted_data_table.schema == "rats.data-table.browser.v1"
  and .body.mounted_data_table.scenario == "data-table.rich-groups-activation.v1"
  and .body.mounted_data_table.target == "meteorite.chromium-linux"
  and .body.mounted_data_table.rich_headers == "pass"
  and .body.mounted_data_table.rich_cells == "pass"
  and .body.mounted_data_table.group_spans == "pass"
  and .body.mounted_data_table.row_number_association == "pass"
  and .body.mounted_data_table.diagnostics == "pass"
  and .body.mounted_data_table.empty_state == "pass"
  and .body.mounted_data_table.long_content == "pass"
  and .body.mounted_data_table.row_identity_reorder == "pass"
  and .body.mounted_data_table.row_identity_replacement == "pass"
  and .body.mounted_data_table.nested_link_distinct == "pass"
  and .body.mounted_data_table.nested_button_distinct == "pass"
  and .body.mounted_data_table.row_click_distinct == "pass"
  and .body.mounted_data_table.keyboard_activation_distinct == "pass"
  and .body.mounted_data_table.modified_click == "pass"
  and .body.mounted_data_table.copy_link_href_preserved == "pass"
  and .body.mounted_data_table.wide_narrow_layout == "pass"
  and .body.mounted_data_table.selection_accepted == "pass"
  and .body.mounted_data_table.diagnostic_count == 5
  and .body.mounted_data_table.authorized_effects == 0
' "$RECEIPT" >/dev/null

jq -e '
  .body.mounted_record_views.schema == "rats.record-views.browser.v1"
  and .body.mounted_record_views.scenario == "record-views.states-bounds-peek.v1"
  and .body.mounted_record_views.target == "meteorite.chromium-linux"
  and .body.mounted_record_views.fact_states == "pass"
  and .body.mounted_record_views.record_states == "pass"
  and .body.mounted_record_views.label_value_relationships == "pass"
  and .body.mounted_record_views.disclosure_keyboard == "pass"
  and .body.mounted_record_views.typed_copy_navigation == "pass"
  and .body.mounted_record_views.bounds_depth_item_text == "pass"
  and .body.mounted_record_views.activity_unknown_total == "pass"
  and .body.mounted_record_views.activity_known_total == "pass"
  and .body.mounted_record_views.activity_order == "pass"
  and .body.mounted_record_views.peek_loading_empty_error_unavailable == "pass"
  and .body.mounted_record_views.peek_loaded_nested_redacted_long == "pass"
  and .body.mounted_record_views.peek_list_equivalence == "pass"
  and .body.mounted_record_views.late_prior_subject_rejected == "pass"
  and .body.mounted_record_views.narrow_light_dark == "pass"
  and .body.mounted_record_views.late_rejected == 1
  and .body.mounted_record_views.authorized_effects == 0
' "$RECEIPT" >/dev/null

jq -e '
  .body.mounted_motion.schema == "rats.motion-twos.browser.v1"
  and .body.mounted_motion.scenario == "motion-twos.default-off-on-twos-reduced.v1"
  and .body.mounted_motion.target == "meteorite.chromium-linux"
  and .body.mounted_motion.frame_hash_algorithm == "blake3"
  and .body.mounted_motion.frame_encoding == "png"
  and .body.mounted_motion.pose_clock_fps == 12
  and .body.mounted_motion.story_count == 8
  and .body.mounted_motion.default_off_settled == "pass"
  and .body.mounted_motion.on_twos_pose_count == "pass"
  and .body.mounted_motion.on_twos_hold_stable == "pass"
  and .body.mounted_motion.reduced_motion_settled == "pass"
  and .body.mounted_motion.layout_stable == "pass"
  and .body.mounted_motion.story_isolation == "pass"
  and .body.mounted_motion.stage_width_px == 72
  and .body.mounted_motion.stage_height_px == 48
  and .body.mounted_motion.stories.dialog.enter_poses == 5
  and .body.mounted_motion.stories.dialog.exit_poses == 3
  and (.body.mounted_motion.stories | keys | sort == ["accordion","dialog","menu","popover","slider","tabs","toast","tooltip"])
  and (.body.mounted_motion.stories | to_entries | map(.value) | all(.default_settled == "pass" and .reduced_settled == "pass" and .hold_stable == "pass" and .settles == "pass"))
  and (.body.mounted_motion.stories | to_entries | all(.value as $story | ($story.enter_frame_hashes | length) == $story.enter_poses and ($story.exit_frame_hashes | length) == $story.exit_poses))
  and (.body.mounted_motion.stories | to_entries | all(.value.enter_frame_hashes + .value.exit_frame_hashes | all(test("^[0-9a-f]{64}$"))))
  and .body.mounted_code_view.schema == "rats.code-view.browser.v1"
  and .body.mounted_code_view.scenario == "code-view.supplied-spans-selection-generation.v1"
  and .body.mounted_code_view.target == "meteorite.chromium-linux"
  and .body.mounted_code_view.text_rejoin == "pass"
  and .body.mounted_code_view.malformed_fallback == "pass"
  and .body.mounted_code_view.final_newline == "pass"
  and .body.mounted_code_view.wrap_isolation == "pass"
  and .body.mounted_code_view.pointer_range_selection == "pass"
  and .body.mounted_code_view.keyboard_range_selection == "pass"
  and .body.mounted_code_view.generation_focus_scroll == "pass"
  and .body.mounted_code_view.stale_generation_rejected == "pass"
  and .body.mounted_code_view.accepted_selection_caller_owned == "pass"
  and .body.mounted_code_view.select_intents == 2
  and .body.mounted_code_view.rejected_intents == 1
  and .body.mounted_code_view.authorized_effects == 0
  and .body.mounted_diff_view.schema == "rats.diff-view.browser.v1"
  and .body.mounted_diff_view.scenario == "diff-view.supplied-coordinates-unified-split.v1"
  and .body.mounted_diff_view.target == "meteorite.chromium-linux"
  and .body.mounted_diff_view.supplied_identity == "pass"
  and .body.mounted_diff_view.added_deleted_renamed == "pass"
  and .body.mounted_diff_view.exact_coordinates == "pass"
  and .body.mounted_diff_view.unified_split_coordinate_equivalence == "pass"
  and .body.mounted_diff_view.annotation_request == "pass"
  and .body.mounted_diff_view.stale_generation_rejected == "pass"
  and .body.mounted_diff_view.select_intents == 2
  and .body.mounted_diff_view.rejected_intents == 1
  and .body.mounted_diff_view.caller_authority_effects == 0
  and .body.mounted_log_view.schema == "rats.log-view.browser.v1"
  and .body.mounted_log_view.scenario == "log-view.chunks-follow-search-retention-lifecycle.v1"
  and .body.mounted_log_view.target == "meteorite.chromium-linux"
  and .body.mounted_log_view.chunk_boundaries == "pass"
  and .body.mounted_log_view.unicode_boundary == "pass"
  and .body.mounted_log_view.inert_markup == "pass"
  and .body.mounted_log_view.follow_at_tail == "pass"
  and .body.mounted_log_view.scroll_away == "pass"
  and .body.mounted_log_view.resume_follow == "pass"
  and .body.mounted_log_view.retention_gap == "pass"
  and .body.mounted_log_view.lifecycle_replacement == "pass"
  and .body.mounted_log_view.late_update_rejected == "pass"
  and .body.mounted_log_view.follow_intents == 2
  and .body.mounted_log_view.selection_intents == 1
  and .body.mounted_log_view.rejected_late_updates == 1
  and .body.mounted_log_view.authorized_effects == 0
  and .body.mounted_navigation_rail.schema == "rats.navigation-rail.browser.v1"
  and .body.mounted_navigation_rail.scenario == "navigation-rail.compact-drawer-independent.v1"
  and .body.mounted_navigation_rail.target == "meteorite.chromium-linux"
  and .body.mounted_navigation_rail.compact_icons == "pass"
  and .body.mounted_navigation_rail.focus_expansion == "pass"
  and .body.mounted_navigation_rail.pin_request_preserved_focus == "pass"
  and .body.mounted_navigation_rail.controlled_props == "pass"
  and .body.mounted_navigation_rail.rail_drawer_selection == "pass"
  and .body.mounted_navigation_rail.duplicate_links == 0
  and .body.mounted_navigation_rail.hidden_keyboard_targets == 0
  and .body.mounted_navigation_rail.escape_close == "pass"
  and .body.mounted_navigation_rail.backdrop_close == "pass"
  and .body.mounted_navigation_rail.focus_restore == "pass"
  and .body.mounted_navigation_rail.independent_instances == "pass"
  and .body.mounted_navigation_rail.href_current == "pass"
  and .body.mounted_navigation_rail.modified_click == "pass"
  and .body.mounted_navigation_rail.copy_link == "pass"
  and .body.mounted_navigation_rail.back_forward == "pass"
  and .body.mounted_navigation_rail.long_label == "pass"
  and .body.mounted_navigation_rail.reduced_motion == "pass"
  and .body.mounted_navigation_rail.authorized_effects == 0
  and .body.mounted_dependency_graph.schema == "rats.dependency-graph.browser.v1"
  and .body.mounted_dependency_graph.scenario == "dependency-graph.dag-diagnostics-stale-selection.v1"
  and .body.mounted_dependency_graph.target == "meteorite.chromium-linux"
  and .body.mounted_dependency_graph.linear == "pass"
  and .body.mounted_dependency_graph.branching == "pass"
  and .body.mounted_dependency_graph.merging == "pass"
  and .body.mounted_dependency_graph.disconnected == "pass"
  and .body.mounted_dependency_graph.empty == "pass"
  and .body.mounted_dependency_graph.unavailable == "pass"
  and .body.mounted_dependency_graph.duplicate_node == "pass"
  and .body.mounted_dependency_graph.duplicate_edge == "pass"
  and .body.mounted_dependency_graph.dangling == "pass"
  and .body.mounted_dependency_graph.cycle == "pass"
  and .body.mounted_dependency_graph.bounds == "pass"
  and .body.mounted_dependency_graph.list_relationships == "pass"
  and .body.mounted_dependency_graph.identity_preserved == "pass"
  and .body.mounted_dependency_graph.keyboard_pointer_parity == "pass"
  and .body.mounted_dependency_graph.controlled_selection == "pass"
  and .body.mounted_dependency_graph.selected_node_removal == "pass"
  and .body.mounted_dependency_graph.stale_gesture_rejected == "pass"
  and .body.mounted_dependency_graph.refresh_selection == "pass"
  and .body.mounted_dependency_graph.graph_bounds == "pass"
  and .body.mounted_dependency_graph.long_label == "pass"
  and .body.mounted_dependency_graph.dark == "pass"
  and .body.mounted_dependency_graph.narrow == "pass"
  and .body.mounted_dependency_graph.reduced_motion == "pass"
  and .body.mounted_dependency_graph.stale_rejections == 1
  and .body.mounted_dependency_graph.authorized_effects == 0
  and .body.mounted_board.schema == "rats.board.browser.v1"
  and .body.mounted_board.scenario == "board.selection-move-drag-ime.v1"
  and .body.mounted_board.target == "meteorite.chromium-linux"
  and .body.mounted_board.selection_retained == "pass"
  and .body.mounted_board.reorder == "pass"
  and .body.mounted_board.filter_removal == "pass"
  and .body.mounted_board.pointer_keyboard_same_destination == "pass"
  and .body.mounted_board.drag_pointer_parity == "pass"
  and .body.mounted_board.membership_unchanged_before_accept == "pass"
  and .body.mounted_board.accepted_membership == "pass"
  and .body.mounted_board.disabled_destination == "pass"
  and .body.mounted_board.display_only_rejected == "pass"
  and .body.mounted_board.escape_clears == "pass"
  and .body.mounted_board.cancel_clears == "pass"
  and .body.mounted_board.reject_clears == "pass"
  and .body.mounted_board.snapshot_change_rejected == "pass"
  and .body.mounted_board.unmount_clears == "pass"
  and .body.mounted_board.range_selection == "pass"
  and .body.mounted_board.embedded_controls == "pass"
  and .body.mounted_board.ime_coexistence == "pass"
  and .body.mounted_board.host_controls == "pass"
  and .body.mounted_board.empty_snapshot == "pass"
  and .body.mounted_board.long_label == "pass"
  and .body.mounted_board.pending_unknown == "pass"
  and .body.mounted_board.narrow == "pass"
  and .body.mounted_board.keyboard_only == "pass"
  and .body.mounted_board.requests == 3
  and .body.mounted_board.accepted_moves == 1
  and .body.mounted_board.authorized_effects == 0
' "$RECEIPT" >/dev/null
jq -e '
  .body.mounted_modal.schema == "rats.modal-focus.browser.v1"
  and .body.mounted_modal.scenario == "dialog.modal-focus-isolation.v1"
  and .body.mounted_modal.target == "meteorite.chromium-linux"
  and .body.mounted_modal.adapter == "met-overlay-dialog.v1"
  and .body.mounted_modal.aria_role == "pass"
  and .body.mounted_modal.aria_modal == "pass"
  and .body.mounted_modal.accessible_name == "pass"
  and .body.mounted_modal.accessible_description == "pass"
  and .body.mounted_modal.initial_focus == "pass"
  and .body.mounted_modal.tab_cycle == "pass"
  and .body.mounted_modal.shift_tab_cycle == "pass"
  and .body.mounted_modal.escape_close == "pass"
  and .body.mounted_modal.focus_return == "pass"
  and .body.mounted_modal.background_key_isolation == "pass"
  and .body.mounted_modal.backdrop_close == "pass"
  and .body.mounted_modal.sibling_isolation == "pass"
  and .body.mounted_modal.remount == "pass"
  and .body.mounted_modal.dismiss_enabled == "pass"
  and .body.mounted_modal.dismiss_close == "pass"
  and .body.mounted_modal.focus_observation == "dom-active-element"
  and .body.mounted_modal.primary_closes == 3
  and .body.mounted_modal.secondary_closes == 1
  and .body.mounted_modal.dismiss_count == 1
  and .body.mounted_modal.action_count == 0
  and .body.mounted_modal.background_keys == 0
  and .body.mounted_modal.background_clicks == 0
  and .body.mounted_modal.field_value == "m"
' "$RECEIPT" >/dev/null
jq -e '
  .body.mounted_menu.schema == "rats.mounted-menu.browser.v1"
  and .body.mounted_menu.scenario == "menu.context-keyboard-disabled-dismiss.v1"
  and .body.mounted_menu.target == "meteorite.chromium-linux"
  and .body.mounted_menu.adapter == "dioxus-primitives-context-menu.v1"
  and .body.mounted_menu.context_open == "pass"
  and .body.mounted_menu.trigger_haspopup == "pass"
  and .body.mounted_menu.menu_role == "pass"
  and .body.mounted_menu.item_roles == "pass"
  and .body.mounted_menu.disabled_item_state == "pass"
  and .body.mounted_menu.roving_focus == "pass"
  and .body.mounted_menu.disabled_activation_refused == "pass"
  and .body.mounted_menu.activation_selects == "pass"
  and .body.mounted_menu.escape_dismiss == "pass"
  and .body.mounted_menu.pointer_event_cleanup == "pass"
  and .body.mounted_menu.cleanup == "pass"
  and .body.mounted_menu.remount == "pass"
  and .body.mounted_menu.item_count == 3
  and .body.mounted_menu.disabled_count == 1
  and .body.mounted_menu.selection_count == 1
  and .body.mounted_menu.disabled_callbacks == 0
  and .body.mounted_command_palette.schema == "rats.mounted-command-palette.browser.v1"
  and .body.mounted_command_palette.scenario == "command-palette.filter-keyboard-pointer-disabled.v1"
  and .body.mounted_command_palette.target == "meteorite.chromium-linux"
  and .body.mounted_command_palette.adapter == "met-command-palette.v1"
  and .body.mounted_command_palette.listbox_role == "pass"
  and .body.mounted_command_palette.option_role == "pass"
  and .body.mounted_command_palette.initial_selection == "pass"
  and .body.mounted_command_palette.query_filter == "pass"
  and .body.mounted_command_palette.match_highlight == "pass"
  and .body.mounted_command_palette.keyboard_activation == "pass"
  and .body.mounted_command_palette.disabled_row_state == "pass"
  and .body.mounted_command_palette.disabled_activation_refused == "pass"
  and .body.mounted_command_palette.escape_dismiss == "pass"
  and .body.mounted_command_palette.cleanup == "pass"
  and .body.mounted_command_palette.remount == "pass"
  and .body.mounted_command_palette.option_count == 3
  and .body.mounted_command_palette.filtered_count == 1
  and .body.mounted_command_palette.selection_count == 1
  and .body.mounted_command_palette.close_count == 1
  and .body.mounted_tree.schema == "rats.mounted-tree.browser.v1"
  and .body.mounted_tree.scenario == "tree.pointer-keyboard-expand-collapse-select.v1"
  and .body.mounted_tree.target == "meteorite.chromium-linux"
  and .body.mounted_tree.adapter == "met-tree.v1"
  and .body.mounted_tree.tree_role == "pass"
  and .body.mounted_tree.treeitem_roles == "pass"
  and .body.mounted_tree.level_posinset_setsize == "pass"
  and .body.mounted_tree.pointer_expand == "pass"
  and .body.mounted_tree.keyboard_first_child == "pass"
  and .body.mounted_tree.keyboard_sibling_traversal == "pass"
  and .body.mounted_tree.keyboard_expand == "pass"
  and .body.mounted_tree.keyboard_select == "pass"
  and .body.mounted_tree.keyboard_collapse == "pass"
  and .body.mounted_tree.leaf_expansion_refused == "pass"
  and .body.mounted_tree.controlled_expansion == "pass"
  and .body.mounted_tree.cleanup == "pass"
  and .body.mounted_tree.remount == "pass"
  and .body.mounted_tree.row_count == 4
  and .body.mounted_tree.toggle_count == 3
  and .body.mounted_tree.selection_count == 1
' "$RECEIPT" >/dev/null

if rg -n 'backendDOMNodeId|nodeId|process|timestamp|screenshot|user-data-dir|/home/|/tmp/|raw protocol|credential|ambient secret' "$RECEIPT"; then
  echo "volatile, private, or unbounded browser data entered the accessibility receipt" >&2
  exit 1
fi

cp "$MANIFEST" "$TMP/stale-manifest.json"
perl -0777 -pi -e 's/("semantic_hash": ")([0-9a-f])/$1 . ($2 eq "0" ? "1" : "0")/e' "$TMP/stale-manifest.json"
rm -f "$TMP/stale-receipt.json"
if run_harness "$TMP/stale-manifest.json" "$TMP/stale-receipt.json" >/dev/null 2>&1; then
  echo "stale semantic identity unexpectedly produced browser accessibility evidence" >&2
  exit 1
fi
if [[ -e "$TMP/stale-receipt.json" ]]; then
  echo "failed stale run published a receipt" >&2
  exit 1
fi

rm -f "$TMP/missing-browser-receipt.json"
if METEORITE_ACCESSIBILITY_BROWSER=missing-browser-fixture \
  cargo run --quiet --manifest-path "$HARNESS" --bin browser-accessibility-harness -- \
    "$DIST" missing-browser-fixture "$MANIFEST" "$MATRIX" \
    "$TMP/missing-browser-receipt.json" >/dev/null 2>&1; then
  echo "missing browser unexpectedly passed accessibility runtime evidence" >&2
  exit 1
fi
if [[ -e "$TMP/missing-browser-receipt.json" ]]; then
  echo "missing-browser run published a stale receipt" >&2
  exit 1
fi

echo "Meteorite browser accessibility runtime evidence passed"
