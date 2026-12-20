# Fleet Command Palette Specification Delta

## Purpose

Extends `ratcore::command_palette` and thin renderer/Aspen adapters (`iced-widgets::command_palette`, Subwayrat, Meteorite, mobile) into a Unified Intent & Fleet Command Palette backed by **Aspen (`brittonr/aspen`)**: projecting **Aspen Dataspace** reactive assertions (`molten-dataspace-core`) into multi-host target chips and action catalogs, routing mutating fleet intents through **Aspen Capability Authority (`molten-capability-authority-core`)** preview cards with 3-line Nickel diff previews, and streaming local `mesh-llm` semantic hits via `onix.mesh.lens.v1` while keeping `ratcore` 100% pure, zero-IO, and Aspen-crate-free.

## ADDED Requirements

### Requirement: Aspen Dataspace reactive host-chip projection with Canario host-space accents

r[fleet_command_palette.host_chips] `ratcore::command_palette` MUST extend `CommandPaletteModel` (without breaking existing Core 10 `CommandPalette` receipts or importing Tokio/Iroh/Molten/Aspen crates) to ingest pure DTOs projected by thin shell adapters from **Aspen Dataspace** reactive assertions (`molten-dataspace-core`, rather than ad-hoc `iroh-smol-kv` or bespoke JSON daemons), parse, toggle, and filter multi-host target chips (`@britton-mac-pro`, `@aspen2`, `@britton-desktop`, `@all`, and live Dataspace peer assertions), resolve each chip's accent color through `ratcore::theme_tokens` Canario host-space lookup, and emit a deterministic diagnostic when an unknown `@host` token is entered without crashing or losing the active query.

#### Scenario: Aspen Dataspace peer assertions scope execution and reject unknown hosts deterministically

r[fleet_command_palette.host_chips.scenario]
- GIVEN a Fleet Command Palette populated from Aspen Dataspace peer assertions for `britton-mac-pro`, `aspen2`, and `britton-desktop`
- WHEN the user enters `@britton-mac-pro @aspen2 restart nginx` and then probes `@ghost-node`
- THEN active target chips MUST contain `[britton-mac-pro, aspen2]` with their Canario accents, the filtered action query MUST be `"restart nginx"`, and `@ghost-node` MUST emit `CommandPaletteDiagnostic::UnknownHostTarget` without clearing the accepted chips.

### Requirement: Aspen Capability Authority action preview cards with bounded 3-line Nickel diff previews

r[fleet_command_palette.action_preview_cards] Every highlighted fleet command candidate MUST project a pure `ActionPreviewCard` routing mutating fleet intents through **Aspen Capability Authority (`molten-capability-authority-core`)** gate metadata: carrying typed summary metadata, target host badges, required capability/UCAN lease scope indicator and authorization route (`ReadOnly` vs `CapabilityGated { scope, lease_protocol: "onix.mesh.lease.v1" }`), and an optional `NickelDiffPreview` bounded to at most 3 inline diff lines (`MAX_INLINE_DIFF_LINES = 3`) with explicit overflow count (`hidden_lines`) and semantic `+`/`-`/`context` line tags so native, TUI, and DOM renderers display identical preview semantics.

#### Scenario: Mutating fleet command projects Aspen Capability Authority gate and 3-line compacted Nickel diff

r[fleet_command_palette.action_preview_cards.scenario]
- GIVEN a highlighted mutating command candidate carrying a 7-line Nickel configuration diff and an Aspen Capability Authority requirement (`service:restart` on `aspen2`)
- WHEN `ActionPreviewCard` is projected
- THEN `inline_diff_lines.len()` MUST equal `3`, `hidden_lines` MUST equal `4`, every line MUST carry a typed `DiffLineKind` (`Added`, `Removed`, `Context`), the card MUST route execution through the Aspen Capability Authority preview gate rather than direct unguarded execution, and changing the highlighted row MUST update the preview card atomically in one transition.

### Requirement: Generation-guarded streaming local `mesh-llm` hits via `onix.mesh.lens.v1`

r[fleet_command_palette.mesh_llm_streaming] Query edits MUST keep deterministic local fuzzy matches and cached Aspen Dataspace assertion candidates immediately selectable at 0 ms while issuing a generation-tagged `SemanticQueryEffect` routed by thin shell adapters over `onix.mesh.lens.v1` via `ratcore::task_slots`; streaming `mesh-llm` semantic hits MUST merge deterministically into the candidate projection only when their generation matches the active slot, and stale chunks from superseded queries MUST be rejected with a typed diagnostic without altering accepted selection.

#### Scenario: Late `onix.mesh.lens.v1` `mesh-llm` hit from a superseded query is rejected without mutating selection

r[fleet_command_palette.mesh_llm_streaming.scenario]
- GIVEN query generation 1 (`"deploy"`) followed immediately by query generation 2 (`"theme"`) with active local selection on `"Switch to OP-XY"`
- WHEN a streaming `onix.mesh.lens.v1` `mesh-llm` chunk tagged generation 1 arrives after generation 2 is active
- THEN the reducer MUST reject the stale chunk with `StaleGeneration`, accepted selection MUST remain `"Switch to OP-XY"`, and a subsequent generation 2 chunk MUST append cleanly with deterministic ordering.

### Requirement: Cross-surface parity and Aspen-crate-free kernel boundary across Iced, Subwayrat, Meteorite, and mobile

r[fleet_command_palette.cross_surface_parity] `iced-widgets::command_palette` (mountable as a 120 Hz `Overlay` surface via `iced-layer-shell`), Subwayrat, Meteorite, and mobile shells MUST bind Aspen Dataspace (`molten-dataspace-core`), Aspen Capability Authority (`molten-capability-authority-core`), and `onix.mesh.lens.v1` strictly in thin shell/adapter layers, drive the Fleet Command Palette strictly through pure `ratcore::command_palette` DTOs, and reproduce byte-identical `rats-sim` model receipts for the canonical host-chip, capability-gated diff-preview, and `onix.mesh.lens.v1` streaming script.

#### Scenario: Four-surface replay yields byte-identical Fleet Command Palette receipts

r[fleet_command_palette.cross_surface_parity.scenario]
- GIVEN the canonical Fleet Command Palette `rats-sim` fixture combining Aspen Dataspace `@aspen2` chip selection, Aspen Capability Authority 3-line Nickel diff inspection, and interleaved `onix.mesh.lens.v1` `mesh-llm` chunks
- WHEN Iced, Subwayrat, Meteorite, and mobile dispatch paths run the fixture
- THEN all four model receipts MUST match byte for byte and `cargo xtask hygiene` MUST confirm zero Tokio, Iroh, Molten, or Aspen crate dependencies in `ratcore`.
