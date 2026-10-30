# Shared Docking Core Convergence Evidence

## Scope

`ratcore::docking` is the renderer-neutral logical docking model for this workspace. This slice adds `met-docking::shared_core`, a Meteorite-facing adapter layer that maps web and TUI logical intents into `ratcore::docking` operations, returns deterministic diagnostics, and restores supported legacy snapshots through the shared core or falls back safely.

Renderer-specific hit testing and visuals remain outside the shared core. The adapter compares panel tree, tab membership, focus, and diagnostics rather than DOM pixels or terminal cells.

## Concept mapping

| Meteorite / shell concept | Shared core concept | Evidence |
| --- | --- | --- |
| Web drag/drop adapter | `SharedDockAdapter::Web` → `DockRenderer::Web` | `web_and_tui_adapters_apply_equivalent_shared_intents` |
| TUI keyboard adapter | `SharedDockAdapter::Tui` → `DockRenderer::Tui` | `web_and_tui_adapters_apply_equivalent_shared_intents` |
| `SplitDirection::Horizontal` / `Vertical` | `DockAxis::Horizontal` / `Vertical` | `SharedDockIntent::SplitFocused` translation |
| Split/tab/focus/resize intents | `DockOperation::{SplitFocused, TabFocused, Focus, ResizeRoot}` | `apply_shared_intents` |
| Split a focused tab in a restored group | Preserve the entire existing tab group as the first split child and insert the new panel as the second | `splitting_a_focused_tab_keeps_its_group_and_allows_nested_splits`; `restored_tab_group_can_split_through_web_and_tui_intents` |
| Rejected operations | Stable `SharedDockDiagnosticCode::OperationRejected` with previous layout preserved | `rejected_adapter_intent_reports_diagnostic_and_keeps_layout` |
| Pointer drag route bridge | Shared pointer drag outcomes become docking `DragEvent` phases without mutating renderer layout state | `pointer_drag_route_becomes_docking_session_event`; `non_drag_and_diagnostic_outcomes_fail_closed` |
| Legacy persisted panel list | Shared `DockLayout` tab group restore | `supported_legacy_snapshot_restores_as_shared_tabs` |
| Unsupported/invalid persisted layouts | Safe fallback plus deterministic migration diagnostics | Unsupported schema, duplicate panel, empty panel ID, and missing focus tests |

## Preset and persistence inventory

| Case | Status | Evidence |
| --- | --- | --- |
| Default preset | Supported migration inventory row | `supported_preset_ids` includes `default`. |
| Focus preset | Supported migration inventory row | `supported_preset_ids` includes `focus`. |
| Split preset | Supported migration inventory row | `supported_preset_ids` includes `split`. |
| Debug preset | Supported migration inventory row | `supported_preset_ids` includes `debug`. |
| Legacy schema version `1` | Supported | `LEGACY_DOCKING_SCHEMA_VERSION` and restore test. |
| Unsupported schema version | Fallback with diagnostic | `unsupported_legacy_schema_falls_back_with_diagnostic`. |
| Duplicate panel IDs | Fallback with diagnostic | `duplicate_legacy_panels_fall_back_with_diagnostic`. |
| Empty legacy root or tab ID | Fallback with `MissingPanel` diagnostic on `panels` | `empty_legacy_root_or_tab_falls_back_with_missing_panel_diagnostic`. |
| Missing focused panel | Fallback with diagnostic | `missing_legacy_focus_falls_back_with_diagnostic`. |

## Validation commands

- `cargo fmt -p met-docking --check`
- `cargo test -p met-docking`
- `cargo test -p ratcore`
- `cargo check -p rat-showcase`
- `cargo check -p met-showcase`
- Cairn proposal/design/tasks gates and lifecycle validation with the generated policy file.

The first attempted filtered ratcore command, `cargo test -p ratcore docking`, matched no test names and reported `141 filtered out`; the full `cargo test -p ratcore` command above is the ratcore evidence for this slice.

The workspace Octet wrapper remains blocked by unrelated `rat-typst` stable ID drift documented in `docs/workspace-validation.md` and `docs/popup-overlay-migration.md`.
