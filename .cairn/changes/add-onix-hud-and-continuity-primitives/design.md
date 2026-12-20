## Context

- `ratcore` enforces a strict Functional Core / Imperative Shell (TEA) boundary: pure models, deterministic reducers, explicit caller-supplied ticks (`NotificationTime`, `pose_started_ms`, `dt_us`), generation-guarded async slots (`ratcore::task_slots`), effects returned as values, and zero renderer, OS, network, clock, or filesystem dependencies.
- `ratcore::command_palette` already owns command filtering, active-row repair, navigation, selection, and cancellation; `ratcore::arlan_vault` owns bounded vault interaction/ownership contracts; `ratcore::popover` owns anchored inspection popover state (`PopoverState`); `ratcore::chrome_primitives` and `ratcore::notification_activity_center` own chrome bars, toasts, and activity projections; `ratcore::timeline_strip`, `ratcore::scrubber`, `ratcore::query`, and `ratcore::fuzzy` own discrete revision timelines, preview/commit drag semantics, structured multi-facet queries, and fuzzy scoring.
- Tile (`crates/tile-core/src/noctalia_plugin_bridge.rs`) establishes strict bar visual-hygiene invariants: `MAX_BAR_PILLS = 2`, `MAX_PILL_LABEL_CHARS = 12`, `MAX_BAR_END_WIDGETS = 12`, `MIN_BAR_SECTION_GAP_LOGICAL_PX = 18`, `:port`/pane suffix stripping, ANSI/multi-line PTY scrubbing, and deterministic `(urgency, priority_rank, host_space, label, stable_id)` compaction.
- `adopt-onix-6pack-tokens-and-120hz-spring-motion` provides the 6-pack WCAG 2.1 Onix tokens, Canario host-space accents, fractional HiDPI snapping, 120 Hz critically-damped springs, and `iced-layer-shell` (`zwlr_layer_shell_v1`) behind `rats-iced`.

## Decisions

### 1. Extend existing `ratcore` modules instead of duplicating parallel state machines

**Choice:** Extend `ratcore::command_palette` for multi-host chips, action preview cards, and generation-guarded `mesh-llm` streaming; extend `ratcore::arlan_vault` + `ratcore::popover` for `LeaseApprovalModel` and audit receipts; extend `ratcore::chrome_primitives` + `ratcore::notification_activity_center` for the Continuity Bar, Mesh Drop pill, and 15-item Clipboard Ring; compose `ratcore::timeline_strip` + `ratcore::scrubber` + `ratcore::query` + `ratcore::fuzzy` for the Semantic Lens & Time-Travel Scrubber; and add a focused `ratcore::control_center` module for typed Nickel-backed toggles and the Generation Diff Switcher. Preserve all existing Core 10 public APIs and conformance receipts unchanged.

**Rationale:** Avoids duplicate copies of selection, focus, scrubber, or notification state (ledger invariant 6) and guarantees every new primitive inherits Core 10 keyboard/pointer/invalid-input conformance semantics.

### 2. Generation-guarded async boundaries for `mesh-llm`, biometrics, Mesh Drop, and `onix activate`

**Choice:** Every asynchronous or host-executed operation — `mesh-llm` semantic streaming, biometric UCAN approval verification, Mesh Drop transfer chunks, snapshot hydration, and atomic `onix activate` generation switching — uses `ratcore::task_slots` generation counters. Pure reducers return declarative `Effect` values; host shells execute them and inject completion, cancellation, or error facts as messages tagged with the issuing generation. Stale-generation arrivals are rejected deterministically with typed diagnostics and never mutate accepted state.

**Rationale:** Eliminates race conditions when typing rapidly in the palette, cancelling a biometric prompt, scrubbing snapshots at 60 fps+, or aborting a generation switch, and makes every failure interleaving testable in `rats-sim`.

### 3. Shared Tile bar-hygiene invariants as pure `ratcore` functions

**Choice:** Codify `MAX_BAR_PILLS = 2`, `MAX_PILL_LABEL_CHARS = 12`, `MAX_BAR_END_WIDGETS = 12`, `MIN_BAR_SECTION_GAP_LOGICAL_PX = 18`, `:port`/pane suffix stripping, ANSI/control/multi-line PTY redaction, and deterministic priority compaction inside `ratcore::chrome_primitives` matching Tile's `noctalia_plugin_bridge` semantics byte for byte. Any overflow pills collapse into a deterministic count badge bound to the expandable `notification_activity_center` tray.

**Rationale:** Prevents status bar clutter, clipping, and accidental raw-PTY or secret leakage across native `iced-layer-shell` bars, Subwayrat TUI status bars, Meteorite web headers, and folded/unfolded mobile viewports.

### 4. Bounded 3-line Nickel diff previews and schema-checked declarative edits

**Choice:** Both Command Palette typed action preview cards and Control Center setting toggles project a pure `NickelDiffPreview` capped at `MAX_INLINE_DIFF_LINES = 3` (with explicit `+N more lines` overflow count and optional secondary expansion via `PopoverState::toggle_secondary`). Control Center toggles validate typed candidate edits against declared schema constraints before emitting an `ApplyNickelPatch` or `ActivateGeneration` effect, blocking invalid configurations closed in the model.

**Rationale:** Gives users immediate, legible, trustworthy visibility into declarative OS mutations without turning a HUD overlay into an unbounded diff viewer.

### 5. Native GPU Iced HUDs plus honest multi-surface parity across TUI, Dioxus, and mobile

**Choice:** Build native GPU Iced adapters in `iced-widgets` (and mount HUDs/bars/pills via `iced-layer-shell` through `rats-iced` on Wayland with 120 Hz spring transitions and fractional HiDPI snapping). Build thin parity adapters in Subwayrat (TUI/Ratzilla), Meteorite (Dioxus DOM), and mobile (`mobile/iced-*` using `ratcore::posture_layout`). Prove identical behavioral semantics across all four surfaces using `rats-sim` byte-identical model receipts, while recording native Wayland, Linux PTY, exact-Chromium, and Android device runtime smokes separately per exact target.

**Rationale:** Delivers a 120 Hz Wayland-native experience that beats macOS/iOS on desktop and Fold hardware while keeping terminal and web sessions first-class citizens of the exact same model.

## Authority Boundaries

- `ratcore` owns all five primitive models, reducers, projections, bar-compaction rules, TTL/expiry state transitions, Nickel diff projection, and BLAKE3 audit receipt hashing.
- `iced-widgets` and `iced-layer-shell` (re-exported via `rats-iced`) own native GPU rendering, Wayland `zwlr_layer_shell_v1` placement, input normalization, and animation frame scheduling.
- `subwayrat`, `meteorite`, and `mobile/iced-*` own only their surface rendering, input normalization, and host effect execution.
- External OS daemons (`tile-daemon`, UCAN signer/biometric authenticator, `mesh-llm`, Mesh Drop daemon, clipboard daemon, `onix activate`) own actual I/O, secrets, and system mutations; `ratcore` never stores raw secrets or performs I/O.

## Non-Claims

- No claim of biometric hardware verification, UCAN cryptographic signing, or real `onix activate` execution inside `ratcore` or `rats-sim`; models verify state transitions and emit deterministic effect/receipt values only.
- Target `<1s` rollback latency is an architectural end-to-end budget for host `onix activate` integration; Rats tests prove pure reducer/UI dispatch latency and non-blocking generation guards, while host activation timing is measured separately by Onix host runtime smokes.
- No Windows, macOS, or iOS native runtime claim until direct host receipts exist.

## Failure and Rollback

- If local `mesh-llm` is unavailable, slow, or times out, the Command Palette continues serving deterministic local fuzzy matches at 0 ms with a non-blocking `SemanticStreamStatus::Unavailable` badge and never blocks keyboard execution.
- If a UCAN lease TTL reaches `0` while awaiting biometric confirmation (or if biometric verification fails/cancels), the pill transitions deterministically to `Expired` or `Denied`, emits a non-approved audit receipt, and blocks late approval messages via generation checks.
- If a Clipboard Ring entry is flagged sensitive/secret by the host metadata classifier, the bar and quick-paste list display a redacted placeholder (`[redacted secret]`) and require explicit unmask intent rather than echoing plaintext.
- If `onix activate` fails during a Control Center generation switch, the host reports `ActivationResult::RolledBack { active_generation, reason }`, and the Generation Diff Switcher restores the confirmed active generation pointer and surfaces the typed failure diagnostic without losing uncommitted draft toggles.
