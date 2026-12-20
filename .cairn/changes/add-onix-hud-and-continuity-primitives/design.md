## Context

- **Aspen (`brittonr/aspen`) is the canonical distributed fabric** driving all five Onix HUD and continuity primitives across hosts — explicitly replacing any ad-hoc `iroh-smol-kv` store or bespoke JSON daemon with Aspen Dataspace reactive assertions (`molten-dataspace-core`), Aspen Capability Authority (`molten-capability-authority-core`, `onix.mesh.lease.v1`), `molten/observe/1` telemetry over `IrohPeerMesh` (`molten/mesh-pool/2`), `onix.mesh.lens.v1` semantic lens streams, `molten-retention-core` World Commits / Prolly Snapshots and `trace debug` `ReplayComplete` capsules, and `kiln aspen-world verify-dag` + Aspen World Commit audit receipts.
- `ratcore` enforces a strict Functional Core / Imperative Shell (TEA) boundary: pure models, deterministic reducers, explicit caller-supplied ticks (`NotificationTime`, `pose_started_ms`, `dt_us`), generation-guarded async slots (`ratcore::task_slots`), effects returned as values, and **zero renderer, OS, network, Tokio, Iroh, Molten/Aspen crate, clock, or filesystem dependencies**. Aspen fabric DTOs enter `ratcore` strictly as plain value messages projected by thin shell/adapter layers.
- `ratcore::command_palette` already owns command filtering, active-row repair, navigation, selection, and cancellation; `ratcore::arlan_vault` owns bounded vault interaction/ownership contracts; `ratcore::popover` owns anchored inspection popover state (`PopoverState`); `ratcore::chrome_primitives` and `ratcore::notification_activity_center` own chrome bars, toasts, and activity projections; `ratcore::timeline_strip`, `ratcore::scrubber`, `ratcore::query`, and `ratcore::fuzzy` own discrete revision timelines, preview/commit drag semantics, structured multi-facet queries, and fuzzy scoring.
- Tile (`crates/tile-core/src/noctalia_plugin_bridge.rs`) establishes strict bar visual-hygiene invariants: `MAX_BAR_PILLS = 2`, `MAX_PILL_LABEL_CHARS = 12`, `MAX_BAR_END_WIDGETS = 12`, `MIN_BAR_SECTION_GAP_LOGICAL_PX = 18`, `:port`/pane suffix stripping, ANSI/multi-line PTY scrubbing, and deterministic `(urgency, priority_rank, host_space, label, stable_id)` compaction.
- `adopt-onix-6pack-tokens-and-120hz-spring-motion` provides the 6-pack WCAG 2.1 Onix tokens, Canario host-space accents, fractional HiDPI snapping, 120 Hz critically-damped springs, and `iced-layer-shell` (`zwlr_layer_shell_v1`) behind `rats-iced`.

## Decisions

### 1. Aspen as the single distributed fabric with a strictly Aspen-crate-free `ratcore` kernel

**Choice:** Bind all five HUD/continuity primitives to **Aspen (`brittonr/aspen`)** in thin host/shell adapters while keeping `ratcore` 100% pure, zero-IO, and free of Tokio, Iroh, Molten, or Aspen crate dependencies:
- **Fleet Command Palette** (`ratcore::command_palette`): projects **Aspen Dataspace** reactive assertions (`molten-dataspace-core`) into host chips and action catalogs, routes mutating fleet intents through **Aspen Capability Authority (`molten-capability-authority-core`)** preview cards, and streams local `mesh-llm` hits via `onix.mesh.lens.v1`.
- **UCAN Biometric Lease Approval Pill** (`ratcore::arlan_vault` + `ratcore::popover`): models **Aspen Capability Authority** lease requests (`onix.mesh.lease.v1`) with hardware-rooted attenuation, instant mid-stream grant revocation feedback, and canonical BLAKE3 Preserves `LeaseAuditReceipt` values.
- **Ambient Mesh Convergence & Continuity Bar** (`ratcore::chrome_primitives` + `ratcore::notification_activity_center`): projects live **Aspen Dataspace** convergence assertions and `molten/observe/1` telemetry (`IrohPeerMesh` LAN/Thunderbolt `molten/mesh-pool/2` transport tiers, Mesh Drop progress, redacted 15-item Clipboard Ring).
- **Semantic Lens & Time-Travel File Scrubber** (`ratcore::timeline_strip` + `ratcore::scrubber` + `ratcore::query` + `ratcore::fuzzy`): scrubs **Aspen World Commits / Prolly Snapshots** (`molten-retention-core`) and `ReplayComplete` capsules from Aspen's Time-Travel Debugger (`trace debug`) at 60 fps+ with zero duplicate storage (referencing immutable content-addressed roots/capsule IDs rather than copying snapshot trees).
- **Declarative Control Center** (`ratcore::control_center`): emits capability-gated Nickel diff previews, mandatory `kiln aspen-world verify-dag` gates, and atomic `onix activate` generation intents backed by Aspen World Commit audit receipts.

**Rationale:** Eliminates parallel `iroh-smol-kv` or bespoke JSON daemon state machines, guarantees a single authoritative distributed fabric across Onix hosts, avoids duplicating selection/focus/scrubber/notification state in `ratcore` (preserving all existing Core 10 public APIs and conformance receipts), and keeps `ratcore` deterministic across x86_64, arm64, and wasm32.

### 2. Generation-guarded async boundaries for `onix.mesh.lens.v1`, `onix.mesh.lease.v1`, `molten/mesh-pool/2`, Prolly snapshots, and `onix activate`

**Choice:** Every asynchronous or Aspen-fabric-executed operation — `onix.mesh.lens.v1` `mesh-llm` semantic streaming, `onix.mesh.lease.v1` biometric verification and mid-stream grant revocation, `molten/mesh-pool/2` Mesh Drop transfer chunks, `molten-retention-core` Prolly Snapshot / `ReplayComplete` capsule hydration, `kiln aspen-world verify-dag` gate evaluation, and atomic `onix activate` generation switching — uses `ratcore::task_slots` generation counters. Pure reducers return declarative `Effect` values; thin Aspen shell adapters execute them and inject completion, revocation, cancellation, or error facts as DTO messages tagged with the issuing generation. Stale-generation arrivals are rejected deterministically with typed diagnostics and never mutate accepted state.

**Rationale:** Eliminates race conditions when typing rapidly in the palette, cancelling or revoking a lease mid-stream, scrubbing Aspen World Commits at 60 fps+, or aborting a generation switch, and makes every interleaving reproducible in `rats-sim`.

### 3. Shared Tile bar-hygiene invariants as pure `ratcore` functions

**Choice:** Codify `MAX_BAR_PILLS = 2`, `MAX_PILL_LABEL_CHARS = 12`, `MAX_BAR_END_WIDGETS = 12`, `MIN_BAR_SECTION_GAP_LOGICAL_PX = 18`, `:port`/pane suffix stripping, ANSI/control/multi-line PTY redaction, and deterministic priority compaction inside `ratcore::chrome_primitives` matching Tile's `noctalia_plugin_bridge` semantics byte for byte. Any overflow pills collapse into a deterministic count badge bound to the expandable `notification_activity_center` tray.

**Rationale:** Prevents status bar clutter, clipping, and accidental raw-PTY or secret leakage across native `iced-layer-shell` bars, Subwayrat TUI status bars, Meteorite web headers, and folded/unfolded mobile viewports.

### 4. Capability-gated 3-line Nickel diff previews and `kiln aspen-world verify-dag` gates

**Choice:** Both Fleet Command Palette mutating action preview cards and Control Center setting toggles project a pure, capability-gated `NickelDiffPreview` capped at `MAX_INLINE_DIFF_LINES = 3` (with explicit `+N more lines` overflow count and optional secondary expansion via `PopoverState::toggle_secondary`), surfacing the required Aspen Capability Authority scope before execution. Control Center toggles validate typed candidate edits against declared schema constraints and require a passing `kiln aspen-world verify-dag` gate receipt before emitting `ApplyNickelPatchEffect` or `ActivateGenerationEffect`, failing closed on schema or DAG verification failure and recording canonical Aspen World Commit audit receipts.

**Rationale:** Gives users immediate, legible, capability-verified visibility into declarative OS mutations and prevents broken or unauthorized generation graphs from reaching `onix activate`.

### 5. Native GPU Iced HUDs plus honest multi-surface parity across TUI, Dioxus, and mobile

**Choice:** Build native GPU Iced adapters in `iced-widgets` (and mount HUDs/bars/pills via `iced-layer-shell` through `rats-iced` on Wayland with 120 Hz spring transitions and fractional HiDPI snapping). Build thin parity and Aspen-fabric adapters in Subwayrat (TUI/Ratzilla), Meteorite (Dioxus DOM), and mobile (`mobile/iced-*` using `ratcore::posture_layout`). Prove identical behavioral semantics across all four surfaces using `rats-sim` byte-identical model receipts, while recording native Wayland, Linux PTY, exact-Chromium, and Android device runtime smokes separately per exact target.

**Rationale:** Delivers a 120 Hz Wayland-native experience that beats macOS/iOS on desktop and Fold hardware while keeping terminal and web sessions first-class citizens of the exact same pure model and Aspen fabric.

## Authority Boundaries

- `ratcore` owns all five primitive models, reducers, Aspen fabric projection DTOs, bar-compaction rules, TTL/expiry/revocation state transitions, capability-gated Nickel diff projection, and canonical BLAKE3 Preserves `LeaseAuditReceipt` / World Commit audit receipt encoding — with zero Tokio, Iroh, Molten, or Aspen crate dependencies.
- `iced-widgets` and `iced-layer-shell` (re-exported via `rats-iced`) own native GPU rendering, Wayland `zwlr_layer_shell_v1` placement, input normalization, and animation frame scheduling.
- Thin shell/adapter layers (native Wayland host shells, Subwayrat, Meteorite, and `mobile/iced-*`) own Aspen fabric subscriptions and effect execution (`molten-dataspace-core`, `molten-capability-authority-core`, `molten-retention-core`, `molten/observe/1`, `IrohPeerMesh` `molten/mesh-pool/2`, `onix.mesh.lease.v1`, `onix.mesh.lens.v1`, `trace debug` `ReplayComplete` capsules, `kiln aspen-world verify-dag`, and `onix activate`), surface rendering, and input normalization.
- Aspen fabric services and host OS daemons (`tile-daemon`, Aspen Capability Authority hardware-rooted UCAN signer/biometric authenticator, `mesh-llm` on `onix.mesh.lens.v1`, `kiln`, and `onix activate`) own actual network I/O, secrets, cryptographic signing, storage, and system mutations; `ratcore` never stores raw secrets, duplicates snapshot storage, or performs I/O.

## Non-Claims

- No claim of live Aspen network transport, `IrohPeerMesh` peering, biometric hardware verification, UCAN cryptographic signing, `kiln aspen-world verify-dag` execution, or real `onix activate` execution inside `ratcore` or `rats-sim`; models verify deterministic state transitions over Aspen DTOs and emit deterministic effect/receipt values only.
- Target `<1s` rollback latency is an architectural end-to-end budget for host `onix activate` integration; Rats tests prove pure reducer/UI dispatch latency, zero-duplicate-storage scrubber references, and non-blocking generation guards, while host activation timing is measured separately by Onix host runtime smokes.
- No Windows, macOS, or iOS native runtime claim until direct host receipts exist.

## Failure and Rollback

- If local `mesh-llm` (`onix.mesh.lens.v1`) is unavailable, slow, or times out, the Command Palette continues serving deterministic local fuzzy matches and Aspen Dataspace cached assertions at 0 ms with a non-blocking `SemanticStreamStatus::Unavailable` badge and never blocks keyboard execution.
- If an Aspen Capability Authority lease (`onix.mesh.lease.v1`) expires (`now >= expires_at`), fails biometric verification, or receives an instant mid-stream grant revocation fact (`Revoked`), the pill transitions deterministically to `Expired`, `Denied`, or `Revoked`, emits a canonical BLAKE3 Preserves `LeaseAuditReceipt`, surfaces immediate revocation feedback, and blocks late approval messages via generation and terminal-state checks.
- If a Clipboard Ring entry replicated via Aspen Dataspace is flagged sensitive/secret by the host metadata classifier, the bar and quick-paste list display a redacted placeholder (`[redacted secret]`) and require explicit unmask intent rather than echoing plaintext.
- If `kiln aspen-world verify-dag` fails or `onix activate` rolls back during a Control Center generation switch, the model blocks unverified activation closed or handles `ActivationOutcome::RolledBack { active_generation, world_commit_digest, reason }` by restoring the confirmed active generation pointer and Aspen World Commit audit receipt without losing uncommitted draft toggles.
