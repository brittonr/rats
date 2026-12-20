# Ambient Mesh Convergence and Continuity Bar Specification Delta

## Purpose

Extends `ratcore::chrome_primitives` and `ratcore::notification_activity_center` with a pure, zero-IO, Aspen-crate-free Ambient Mesh Convergence & Continuity Bar model projecting live **Aspen Dataspace** convergence assertions (`molten-dataspace-core`) and `molten/observe/1` fabric telemetry (LAN/Thunderbolt `IrohPeerMesh` `molten/mesh-pool/2` transport tier, active Mesh Drop progress, and a redacted 15-item Clipboard Ring) strictly enforcing Tile's bar compaction and sanitization budget across `iced-widgets` (`iced-layer-shell` `Top` bar), Subwayrat, Meteorite, and mobile shells.

## ADDED Requirements

### Requirement: Deterministic Aspen Dataspace convergence and `molten/observe/1` transport-tier projection

r[ambient_mesh_continuity_bar.convergence_projection] `ratcore::chrome_primitives` MUST provide a pure `MeshConvergenceBarModel` projecting deterministic fleet convergence and transport-tier summaries from caller-supplied DTOs derived by thin shell adapters from **Aspen Dataspace** convergence assertions and `molten/observe/1` telemetry over `IrohPeerMesh` (`molten/mesh-pool/2`) — rather than ad-hoc `iroh-smol-kv` or bespoke JSON polling — formatting healthy and degraded states deterministically (for example `4/4 converged · 10 Gbps LAN`, `4/4 converged · Thunderbolt`, or `3/4 drifting · Relay`) with zero ambient network polling or Molten/Iroh crate imports inside `ratcore`.

#### Scenario: Aspen Dataspace peer drift assertion updates convergence status without mutating unrelated bar state

r[ambient_mesh_continuity_bar.convergence_projection.scenario]
- GIVEN a Continuity Bar projecting `4/4 converged · 10 Gbps LAN` from Aspen Dataspace and `molten/observe/1` `IrohPeerMesh` `molten/mesh-pool/2` telemetry with an open Clipboard Ring selection
- WHEN an Aspen Dataspace assertion reports `aspen2` drifted while `molten/observe/1` reports the active tier switched to `Thunderbolt`
- THEN the convergence summary MUST transition deterministically to `3/4 drifting · Thunderbolt` with warning tone while preserving the Clipboard Ring cursor.

### Requirement: Tile bar-pill compaction, label sanitization, and raw-PTY redaction invariants

r[ambient_mesh_continuity_bar.tile_compaction_budget] `ratcore::chrome_primitives` MUST enforce Tile's exact bar visual-hygiene constants as pure functions: `MAX_BAR_PILLS = 2`, `MAX_PILL_LABEL_CHARS = 12`, `MAX_BAR_END_WIDGETS = 12`, and `MIN_BAR_SECTION_GAP_LOGICAL_PX = 18`; every pill label MUST strip `:port`/pane suffixes, scrub ANSI escape sequences and multi-line raw PTY payloads, exclude non-`PublicMetadata` rows, deduplicate by stable ID, sort deterministically by `(urgency, priority_rank, host_space, label, stable_id)`, cap visible bar pills at `2`, and project overflow count cleanly into the `notification_activity_center` drawer.

#### Scenario: Four incoming bar pills with raw PTY and `:port` suffixes compact cleanly to 2 safe pills

r[ambient_mesh_continuity_bar.tile_compaction_budget.scenario]
- GIVEN four bar pill candidates including `"aspen2:8443\x1b[31m\nraw-pty"`, one non-`PublicMetadata` entry, and two higher-urgency Mesh Drop / Aspen fleet pills
- WHEN `compact_continuity_bar_pills` runs
- THEN the returned visible slice MUST have length `<= 2`, every visible label MUST have `<= 12` Unicode scalar characters with zero `:port`, ANSI, or newline characters, the non-`PublicMetadata` entry MUST be dropped, and the remaining overflow pill MUST appear in the expandable activity drawer count.

### Requirement: Aspen `molten/mesh-pool/2` Mesh Drop progress and 15-item Clipboard Ring quick-paste

r[ambient_mesh_continuity_bar.mesh_drop_and_clipboard_ring] `ratcore::notification_activity_center` and `ratcore::chrome_primitives` MUST model active Mesh Drop transfers transported over `IrohPeerMesh` `molten/mesh-pool/2` (bounded `bytes_transferred / total_bytes`, transport tier badge, peer Canario host accent, cancel/inspect intents, and generation-guarded chunk DTOs) alongside a bounded 15-item Clipboard Ring (`CLIPBOARD_RING_CAPACITY = 15`) projected from Aspen Dataspace assertions supporting deterministic FIFO eviction, source host badge, content-kind tag, quick-paste intent emission, and mandatory redaction (`[redacted secret]`) for host-flagged sensitive entries unless explicitly unmasked.

#### Scenario: 16th Aspen Clipboard Ring entry evicts oldest item and sensitive items stay redacted by default

r[ambient_mesh_continuity_bar.mesh_drop_and_clipboard_ring.scenario]
- GIVEN a full 15-item Clipboard Ring projected from Aspen Dataspace where item 16 arrives marked `sensitive = true`
- WHEN item 16 is ingested and projected for the Continuity Bar quick-paste list
- THEN ring length MUST remain `15`, item 1 MUST be evicted, and item 16's projected preview MUST render `[redacted secret]` rather than its raw payload until an explicit unmask intent is dispatched.

### Requirement: Native `Top` layer-shell bar and cross-surface Aspen adapter parity

r[ambient_mesh_continuity_bar.multi_surface_parity] `iced-widgets` MUST render the Continuity Bar with HiDPI-snapped spacing respecting `MIN_BAR_SECTION_GAP_LOGICAL_PX = 18` (mountable as an `iced-layer-shell` `Top` surface with exclusive zone), and thin Aspen shell adapters in Wayland, Subwayrat, Meteorite, and mobile MUST translate Aspen Dataspace and `molten/observe/1` / `molten/mesh-pool/2` events into pure `ratcore` DTOs, delegate all compaction, Mesh Drop, and Clipboard Ring state to `ratcore`, and produce byte-identical `rats-sim` receipts.

#### Scenario: Four-surface replay matches byte for byte on Aspen telemetry, Mesh Drop, and Clipboard Ring workflow

r[ambient_mesh_continuity_bar.multi_surface_parity.scenario]
- GIVEN the canonical Continuity Bar `rats-sim` fixture exercising Aspen Dataspace convergence drift, `molten/observe/1` `IrohPeerMesh` tier transitions, `molten/mesh-pool/2` Mesh Drop progress, 16-item Clipboard Ring eviction, and Tile pill compaction
- WHEN Iced, Subwayrat, Meteorite, and mobile dispatch paths run the fixture
- THEN all four receipts MUST match byte for byte.
