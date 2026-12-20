# Fleet Command Palette Specification Delta

## Purpose

Extends `ratcore::command_palette` and renderer adapters (`iced-widgets::command_palette`, Subwayrat, Meteorite, mobile) into a Unified Intent & Fleet Command Palette supporting multi-host target chips, typed action preview cards with 3-line Nickel diff previews, and generation-guarded streaming local `mesh-llm` semantic results.

## ADDED Requirements

### Requirement: Multi-host target chips with Canario host-space accents

r[fleet_command_palette.host_chips] `ratcore::command_palette` MUST extend `CommandPaletteModel` (without breaking existing Core 10 `CommandPalette` receipts) to parse, toggle, and filter multi-host target chips (`@britton-mac-pro`, `@aspen2`, `@britton-desktop`, `@all`, and caller-supplied host catalogs), resolve each chip's accent color through `ratcore::theme_tokens` Canario host-space lookup, and emit a deterministic diagnostic when an unknown `@host` token is entered without crashing or losing the active query.

#### Scenario: Multi-host target chips scope execution and reject unknown hosts deterministically

r[fleet_command_palette.host_chips.scenario]
- GIVEN a Fleet Command Palette configured with known hosts `britton-mac-pro`, `aspen2`, and `britton-desktop`
- WHEN the user enters `@britton-mac-pro @aspen2 restart nginx` and then probes `@ghost-node`
- THEN active target chips MUST contain `[britton-mac-pro, aspen2]` with their Canario accents, the filtered action query MUST be `"restart nginx"`, and `@ghost-node` MUST emit `CommandPaletteDiagnostic::UnknownHostTarget` without clearing the accepted chips.

### Requirement: Typed action preview cards with bounded 3-line Nickel diff previews

r[fleet_command_palette.action_preview_cards] Every highlighted fleet command candidate MUST project a pure `ActionPreviewCard` containing typed summary metadata, target host badges, required privilege/UCAN scope indicator, and an optional `NickelDiffPreview` bounded to at most 3 inline diff lines (`MAX_INLINE_DIFF_LINES = 3`) with explicit overflow count (`hidden_lines`) and semantic `+`/`-`/`context` line tags so native, TUI, and DOM renderers display identical preview semantics.

#### Scenario: A 7-line Nickel diff compacts deterministically to 3 inline lines plus overflow count

r[fleet_command_palette.action_preview_cards.scenario]
- GIVEN a highlighted command candidate carrying a 7-line Nickel configuration diff
- WHEN `ActionPreviewCard` is projected
- THEN `inline_diff_lines.len()` MUST equal `3`, `hidden_lines` MUST equal `4`, every line MUST carry a typed `DiffLineKind` (`Added`, `Removed`, `Context`), and changing the highlighted row MUST update the preview card atomically in one transition.

### Requirement: Generation-guarded streaming local `mesh-llm` semantic results

r[fleet_command_palette.mesh_llm_streaming] Query edits MUST keep deterministic local fuzzy matches immediately selectable at 0 ms while issuing a generation-tagged `SemanticQueryEffect` via `ratcore::task_slots`; streaming `mesh-llm` semantic chunks MUST merge deterministically into the candidate projection only when their generation matches the active slot, and stale chunks from superseded queries MUST be rejected with a typed diagnostic without altering accepted selection.

#### Scenario: Late `mesh-llm` chunk from a superseded query is rejected without mutating selection

r[fleet_command_palette.mesh_llm_streaming.scenario]
- GIVEN query generation 1 (`"deploy"`) followed immediately by query generation 2 (`"theme"`) with active local selection on `"Switch to OP-XY"`
- WHEN a streaming `mesh-llm` chunk tagged generation 1 arrives after generation 2 is active
- THEN the reducer MUST reject the stale chunk with `StaleGeneration`, accepted selection MUST remain `"Switch to OP-XY"`, and a subsequent generation 2 chunk MUST append cleanly with deterministic ordering.

### Requirement: Cross-surface parity across Iced, Subwayrat, Meteorite, and mobile

r[fleet_command_palette.cross_surface_parity] `iced-widgets::command_palette` (mountable as a 120 Hz `Overlay` surface via `iced-layer-shell`), Subwayrat, Meteorite, and mobile shells MUST drive the Fleet Command Palette strictly through `ratcore::command_palette` and reproduce byte-identical `rats-sim` model receipts for the canonical host-chip, diff-preview, and `mesh-llm` streaming script.

#### Scenario: Four-surface replay yields byte-identical Fleet Command Palette receipts

r[fleet_command_palette.cross_surface_parity.scenario]
- GIVEN the canonical Fleet Command Palette `rats-sim` fixture combining `@aspen2` chip selection, 3-line Nickel diff inspection, and interleaved `mesh-llm` chunks
- WHEN Iced, Subwayrat, Meteorite, and mobile dispatch paths run the fixture
- THEN all four model receipts MUST match byte for byte.
