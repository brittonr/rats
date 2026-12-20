## Phase 1: Primitive 1 — Unified Intent & Fleet Command Palette

- [ ] [serial] r[fleet_command_palette.host_chips] Extend `ratcore::command_palette` with multi-host target chip parsing/toggling (`@britton-mac-pro`, `@aspen2`, `@britton-desktop`, `@all`), Canario host-space accent resolution via `ratcore::theme_tokens`, and `UnknownHostTarget` diagnostics while preserving Core 10 receipts.
- [ ] [parallel] r[fleet_command_palette.host_chips.scenario] Test `@britton-mac-pro @aspen2 restart nginx` chip extraction and `@ghost-node` diagnostic without clearing accepted chips.
- [ ] [serial] r[fleet_command_palette.action_preview_cards] Add `ActionPreviewCard` and bounded 3-line `NickelDiffPreview` (`MAX_INLINE_DIFF_LINES = 3`, `hidden_lines`, typed `DiffLineKind`) projection to `ratcore::command_palette`.
- [ ] [parallel] r[fleet_command_palette.action_preview_cards.scenario] Test 7-line Nickel diff compacts to 3 inline lines + `hidden_lines = 4` and updates atomically on highlight change.
- [ ] [serial] r[fleet_command_palette.mesh_llm_streaming] Wire generation-guarded (`ratcore::task_slots`) streaming local `mesh-llm` semantic result ingestion alongside 0 ms local fuzzy matching in `ratcore::command_palette`.
- [ ] [parallel] r[fleet_command_palette.mesh_llm_streaming.scenario] Test late generation 1 `mesh-llm` chunk arriving during generation 2 is rejected with `StaleGeneration` without mutating active selection.
- [ ] [serial] r[fleet_command_palette.cross_surface_parity] Implement native Iced widget updates in `iced-widgets::command_palette` (mountable on `iced-layer-shell` `Overlay`) plus Subwayrat, Meteorite, and mobile adapters and four-surface `rats-sim` fixture.
- [ ] [parallel] r[fleet_command_palette.cross_surface_parity.scenario] Verify four-surface `rats-sim` replay produces byte-identical Fleet Command Palette receipts.

## Phase 2: Primitive 2 — UCAN Biometric Lease Approval Pill

- [ ] [serial] r[ucan_lease_approval_pill.model_and_ttl] Add pure `LeaseApprovalModel` to `ratcore::arlan_vault` (composed with `ratcore::popover::PopoverState`) with scope badge, Canario host/agent identity, and deterministic caller-clocked TTL expiry.
- [ ] [parallel] r[ucan_lease_approval_pill.model_and_ttl.scenario] Test lease expiring at tick `30_000` during `AwaitingBiometric` transitions to `Expired` and rejects late `BiometricSucceeded`.
- [ ] [serial] r[ucan_lease_approval_pill.decisions_and_attenuation] Implement 1-click/biometric `Approve`, `Attenuate` (strictly narrowing scope/TTL), and `Deny` transitions with generation-guarded `BiometricChallengeEffect`.
- [ ] [parallel] r[ucan_lease_approval_pill.decisions_and_attenuation.scenario] Test widening attenuation (`fs:write` or TTL `600s` > `300s`) fails closed with `LeaseApprovalDiagnostic::AttenuationMustNarrow` while narrowing succeeds.
- [ ] [serial] r[ucan_lease_approval_pill.audit_receipt] Emit deterministic `LeaseAuditReceipt` with canonical BLAKE3 digest on every terminal state transition.
- [ ] [parallel] r[ucan_lease_approval_pill.audit_receipt.scenario] Verify identical approval sequences emit byte-identical BLAKE3 audit digests and a 1-tick TTL delta changes the digest.
- [ ] [serial] r[ucan_lease_approval_pill.multi_surface_adapters] Implement `iced-widgets::lease_approval_pill` (120 Hz spring entrance, `iced-layer-shell` `Overlay` compatible) plus Subwayrat, Meteorite, and mobile adapters and `rats-sim` fixture.
- [ ] [parallel] r[ucan_lease_approval_pill.multi_surface_adapters.scenario] Verify four-surface `rats-sim` replay produces byte-identical UCAN lease approval receipts.

## Phase 3: Primitive 3 — Ambient Mesh Convergence & Continuity Bar

- [ ] [serial] r[ambient_mesh_continuity_bar.convergence_projection] Add `MeshConvergenceBarModel` to `ratcore::chrome_primitives` projecting deterministic fleet convergence and link-class summaries (`4/4 converged · 10 Gbps LAN`, degraded/drifting states).
- [ ] [parallel] r[ambient_mesh_continuity_bar.convergence_projection.scenario] Test peer drift fact transitions summary to `3/4 drifting · 10 Gbps LAN` without mutating Clipboard Ring cursor.
- [ ] [serial] r[ambient_mesh_continuity_bar.tile_compaction_budget] Codify Tile's bar hygiene constants (`MAX_BAR_PILLS = 2`, `MAX_PILL_LABEL_CHARS = 12`, `MAX_BAR_END_WIDGETS = 12`, `MIN_BAR_SECTION_GAP_LOGICAL_PX = 18`), `:port`/pane stripping, ANSI/raw-PTY scrubbing, and deterministic priority compaction in `ratcore::chrome_primitives`.
- [ ] [parallel] r[ambient_mesh_continuity_bar.tile_compaction_budget.scenario] Test four incoming pills with `:port`, ANSI, multi-line PTY, and non-`PublicMetadata` rows compact to `<= 2` clean `<= 12`-char pills plus overflow drawer count.
- [ ] [serial] r[ambient_mesh_continuity_bar.mesh_drop_and_clipboard_ring] Add Mesh Drop progress pill and bounded 15-item Clipboard Ring (`CLIPBOARD_RING_CAPACITY = 15`) with quick-paste and default `[redacted secret]` masking in `ratcore::notification_activity_center` and `ratcore::chrome_primitives`.
- [ ] [parallel] r[ambient_mesh_continuity_bar.mesh_drop_and_clipboard_ring.scenario] Test 16th clipboard entry evicts oldest item and sensitive items project `[redacted secret]` until explicit unmask intent.
- [ ] [serial] r[ambient_mesh_continuity_bar.multi_surface_parity] Build `iced-widgets::continuity_bar` (`iced-layer-shell` `Top` bar exclusive zone, `>= 18px` section gaps) plus Subwayrat, Meteorite, and mobile adapters and `rats-sim` fixture.
- [ ] [parallel] r[ambient_mesh_continuity_bar.multi_surface_parity.scenario] Verify four-surface `rats-sim` replay produces byte-identical Continuity Bar receipts.

## Phase 4: Primitive 4 — Semantic Lens & Time-Travel File Scrubber

- [ ] [serial] r[semantic_lens_time_travel_scrubber.snapshot_rewind] Compose `ratcore::timeline_strip` + `ratcore::scrubber` into `TimeTravelLensModel` with non-mutating 60 fps+ preview, single release commit (`LoadSnapshotEffect`), and cancel-to-HEAD restoration.
- [ ] [parallel] r[semantic_lens_time_travel_scrubber.snapshot_rewind.scenario] Test 60 preview steps + `Cancel` emit zero commits and restore HEAD, while `Release` emits exactly one `LoadSnapshotEffect`.
- [ ] [serial] r[semantic_lens_time_travel_scrubber.semantic_lenses] Wire live multi-facet semantic lenses (`host`, `tags`, `mime/kind`, `modified`, `diff_status`) through `ratcore::query` and `ratcore::fuzzy`.
- [ ] [parallel] r[semantic_lens_time_travel_scrubber.semantic_lenses.scenario] Test combined `host == "aspen2"` + `diff_status == "Modified"` + fuzzy `"nickel"` returns deterministic ranked subset and clears cleanly.
- [ ] [serial] r[semantic_lens_time_travel_scrubber.virtualized_cross_surface] Implement `iced-widgets::semantic_lens` (virtualized via `ratcore::viewport` + `iced-widgets::timeline_strip`/`scrubber`) plus Subwayrat, Meteorite, and mobile adapters and 60 fps `rats-sim` fixture.
- [ ] [parallel] r[semantic_lens_time_travel_scrubber.virtualized_cross_surface.scenario] Test 100,000-entry 30-snapshot 60 fps replay materializes only visible rows, rejects stale snapshot replies, and matches byte for byte across all four surfaces.

## Phase 5: Primitive 5 — Declarative Control Center & Generation Diff Switcher

- [ ] [serial] r[declarative_control_center.typed_nickel_toggles] Add `ratcore::control_center` (`ControlCenterModel`) binding typed 6-pack theme, density, motion, shader, and mesh policy toggles to live schema-checked `NickelDiffPreview`.
- [ ] [parallel] r[declarative_control_center.typed_nickel_toggles.scenario] Test toggling `op-xy` -> `braun-tp1` and `studio` -> `zen` projects exact Nickel diff lines and rejects `"invalid-pack"` with zero emitted effects.
- [ ] [serial] r[declarative_control_center.generation_rollback_rail] Implement `GenerationRail` with immutable generation diff summaries, generation-guarded atomic `ActivateGenerationEffect` (`target_budget_ms: 1_000`), overlap rejection (`ActivationInProgress`), and `RolledBack` state recovery.
- [ ] [parallel] r[declarative_control_center.generation_rollback_rail.scenario] Test overlapping activation fails with `ActivationInProgress` and `RolledBack { active_generation: 42 }` restores confirmed active generation while keeping uncommitted draft toggles.
- [ ] [serial] r[declarative_control_center.cross_surface_and_evidence] Implement `iced-widgets::control_center` plus Subwayrat, Meteorite, and mobile adapters, cross-surface `rats-sim` receipts, and exact-target Wayland/PTY/Chromium/Android runtime smoke checks.
- [ ] [parallel] r[declarative_control_center.cross_surface_and_evidence.scenario] Verify parity validator keeps Wayland and Meteorite runtime cells missing when only `rats-sim` receipts exist.

## Phase 6: Closeout & Verification

- [ ] [serial] r[declarative_control_center.cross_surface_and_evidence] Update `docs/renderer-parity-matrix.md` and `docs/package-inventory.tsv`, run workspace tests (`cargo test -p ratcore -p rats-sim -p iced-widgets -p rats-iced`), `cargo fmt --check`, `cargo xtask hygiene`, and Cairn validation gates.
