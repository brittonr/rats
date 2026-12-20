# Ambient Mesh Convergence and Continuity Bar Specification Delta

## Purpose

Extends `ratcore::chrome_primitives` and `ratcore::notification_activity_center` with a pure Ambient Mesh Convergence & Continuity Bar model, Mesh Drop progress pill, and 15-item Clipboard Ring strictly enforcing Tile's bar compaction and sanitization budget across `iced-widgets` (`iced-layer-shell` `Top` bar), Subwayrat, Meteorite, and mobile shells.

## ADDED Requirements

### Requirement: Deterministic fleet convergence and link-class status projection

r[ambient_mesh_continuity_bar.convergence_projection] `ratcore::chrome_primitives` MUST provide a pure `MeshConvergenceBarModel` projecting deterministic fleet convergence summaries from caller-supplied peer facts (for example `4/4 converged · 10 Gbps LAN` when all peers are healthy, or explicit degraded/drifting counts and link class such as `3/4 drifting · WireGuard` when peers diverge), with zero ambient network polling inside `ratcore`.

#### Scenario: Peer drift updates convergence status deterministically without mutating unrelated bar state

r[ambient_mesh_continuity_bar.convergence_projection.scenario]
- GIVEN a Continuity Bar showing `4/4 converged · 10 Gbps LAN` with an open Clipboard Ring selection
- WHEN a peer-status fact reports `aspen2` drifted
- THEN the convergence summary MUST transition deterministically to `3/4 drifting · 10 Gbps LAN` with warning tone while preserving the Clipboard Ring cursor.

### Requirement: Tile bar-pill compaction, label sanitization, and raw-PTY redaction invariants

r[ambient_mesh_continuity_bar.tile_compaction_budget] `ratcore::chrome_primitives` MUST enforce Tile's exact bar visual-hygiene constants as pure functions: `MAX_BAR_PILLS = 2`, `MAX_PILL_LABEL_CHARS = 12`, `MAX_BAR_END_WIDGETS = 12`, and `MIN_BAR_SECTION_GAP_LOGICAL_PX = 18`; every pill label MUST strip `:port`/pane suffixes, scrub ANSI escape sequences and multi-line raw PTY payloads, exclude non-`PublicMetadata` rows, deduplicate by stable ID, sort deterministically by `(urgency, priority_rank, host_space, label, stable_id)`, cap visible bar pills at `2`, and project overflow count cleanly into the `notification_activity_center` drawer.

#### Scenario: Four incoming bar pills with raw PTY and `:port` suffixes compact cleanly to 2 safe pills

r[ambient_mesh_continuity_bar.tile_compaction_budget.scenario]
- GIVEN four bar pill candidates including `"aspen2:8443\x1b[31m\nraw-pty"`, one non-`PublicMetadata` entry, and two higher-urgency Mesh Drop / fleet pills
- WHEN `compact_continuity_bar_pills` runs
- THEN the returned visible slice MUST have length `<= 2`, every visible label MUST have `<= 12` Unicode scalar characters with zero `:port`, ANSI, or newline characters, the non-`PublicMetadata` entry MUST be dropped, and the remaining overflow pill MUST appear in the expandable activity drawer count.

### Requirement: Active Mesh Drop progress and 15-item Clipboard Ring quick-paste

r[ambient_mesh_continuity_bar.mesh_drop_and_clipboard_ring] `ratcore::notification_activity_center` and `ratcore::chrome_primitives` MUST model active Mesh Drop transfers (bounded `bytes_transferred / total_bytes`, peer Canario host accent, cancel/inspect intents, and generation-guarded chunk updates) alongside a bounded 15-item Clipboard Ring (`CLIPBOARD_RING_CAPACITY = 15`) supporting deterministic FIFO eviction, source host badge, content-kind tag, quick-paste intent emission, and mandatory redaction (`[redacted secret]`) for host-flagged sensitive entries unless explicitly unmasked.

#### Scenario: 16th clipboard entry evicts oldest item and sensitive items stay redacted by default

r[ambient_mesh_continuity_bar.mesh_drop_and_clipboard_ring.scenario]
- GIVEN a full 15-item Clipboard Ring where item 16 arrives marked `sensitive = true`
- WHEN item 16 is ingested and projected for the Continuity Bar quick-paste list
- THEN ring length MUST remain `15`, item 1 MUST be evicted, and item 16's projected preview MUST render `[redacted secret]` rather than its raw payload until an explicit unmask intent is dispatched.

### Requirement: Native `Top` layer-shell bar and cross-surface parity

r[ambient_mesh_continuity_bar.multi_surface_parity] `iced-widgets` MUST render the Continuity Bar with HiDPI-snapped spacing respecting `MIN_BAR_SECTION_GAP_LOGICAL_PX = 18` (mountable as an `iced-layer-shell` `Top` surface with exclusive zone), and Subwayrat, Meteorite, and mobile adapters MUST delegate all compaction, Mesh Drop, and Clipboard Ring state to `ratcore` and produce byte-identical `rats-sim` receipts.

#### Scenario: Four-surface replay matches byte for byte on Mesh Drop + Clipboard Ring workflow

r[ambient_mesh_continuity_bar.multi_surface_parity.scenario]
- GIVEN the canonical Continuity Bar `rats-sim` fixture exercising convergence drift, Mesh Drop progress, 16-item Clipboard Ring eviction, and pill compaction
- WHEN Iced, Subwayrat, Meteorite, and mobile dispatch paths run the fixture
- THEN all four receipts MUST match byte for byte.
