## Phase 1: Canonical 6-Pack Onix Tokens & Contrast Parity

- [ ] [serial] r[onix_six_pack_tokens.catalog_parity] Author all six canonical Onix hardware theme packs (`op-xy`, `op-1-field`, `braun-tp1`, `e-ink-focus`, `kanagawa`, `tokyo-night`) in `themes/rats-theme-tokens.ncl`, regenerate `ratcore/src/generated/theme/`, and wire lossless semantic-role mapping in `ratcore::theme_tokens`.
- [ ] [parallel] r[onix_six_pack_tokens.catalog_parity.scenario] Add cross-catalog hex parity test verifying every surface, ink, accent, and pair token matches Tile's `config/themes/onix-packs.ncl` byte for byte; RED probe mutating `op-xy` `accent.primary` fails naming pack and token.
- [ ] [serial] r[onix_six_pack_tokens.wcag_contrast] Enforce WCAG 2.1 relative-luminance contrast floors (`7.0`, `4.5`, `3.5`, `3.0`) in both `themes/rats-theme-tokens.ncl` and `ratcore::theme_tokens::contrast`.
- [ ] [parallel] r[onix_six_pack_tokens.wcag_contrast.scenario] Add contrast regression test confirming low-contrast `host_spaces.aspen2` (`2.4`) fails closed with `ThemeIssueCode::InsufficientContrast`.
- [ ] [serial] r[onix_six_pack_tokens.ansi_and_host_spaces] Expose ANSI-16 (`terminal`, `terminal_bright`, `cursor`, `cursor_text`) and all seven Canario host-space accents with typed unknown-host fallback diagnostics in `ratcore::theme_tokens`.
- [ ] [parallel] r[onix_six_pack_tokens.ansi_and_host_spaces.scenario] Test known host (`britton-desktop` -> `#FF4500`) and unknown host (`unknown-box` -> `accent.secondary` + diagnostic) lookup in `ratcore::theme_tokens`.
- [ ] [serial] r[onix_six_pack_tokens.typography_and_density] Add `Berkeley Mono` + humanist sans typography scale and `compact`/`studio`/`zen` Onix density modes in `ratcore::theme_tokens` and project them into `iced-widgets::theme`, Subwayrat, and Meteorite CSS exports.
- [ ] [parallel] r[onix_six_pack_tokens.typography_and_density.scenario] Verify `iced-widgets::theme` density transitions (`compact` < `studio` < `zen`) update metrics strictly while leaving all projected colors unchanged.
- [ ] [serial] r[onix_six_pack_tokens.generated_freshness] Wire `validate_theme_artifact_freshness` and `cargo xtask` freshness checks for the expanded 6-pack generated Rust and CSS theme artifacts.
- [ ] [parallel] r[onix_six_pack_tokens.generated_freshness.scenario] Probe modifying `themes/rats-theme-tokens.ncl` without regeneration fails with `ThemeIssueCode::StaleGeneratedOutput`.

## Phase 2: Fractional HiDPI Snapping & 120 Hz Spring Motion

- [ ] [serial] r[hidpi_spring_motion.fractional_hidpi_snapping] Implement `HiDpiScale` milliscale math (`snap_physical_px`, `snap_hairline_px`, `snap_rect_px`) in `ratcore::theme_tokens` and wire snapping into `iced-widgets` borders, dividers, bars, and overlay frames.
- [ ] [parallel] r[hidpi_spring_motion.fractional_hidpi_snapping.scenario] Test adjacent panels and 1 px hairline dividers across scales `1.0`, `1.25`, `1.5`, `1.75`, `2.0`, `2.25`, and `3.0` for exact physical pixel alignment and zero seams.
- [ ] [serial] r[hidpi_spring_motion.zero_layout_shift] Add layout-shift invariance tests and property checks ensuring scale round-trips and density transitions introduce zero rounding drift or sibling overlap.
- [ ] [parallel] r[hidpi_spring_motion.zero_layout_shift.scenario] Verify `1.0x -> 1.5x -> 2.25x -> 1.25x -> 1.0x` layout round-trip reproduces byte-identical snapped geometry.
- [ ] [serial] r[hidpi_spring_motion.spring_solver] Add critically-damped `SpringProfile`, `SpringState`, `MotionPreference::{FullSpring, OnTwos, Reduced}`, and fixed-step integration (`8_333 us` / `16_667 us`) to `ratcore::motion_twos` alongside the existing 12 fps on-twos clock, and wire into `iced-widgets`.
- [ ] [parallel] r[hidpi_spring_motion.spring_solver.scenario] Verify `HudSnap` spring converges monotonically from `0.0` to `1.0` with zero overshoot at 120 Hz and snaps immediately on step 0 under `MotionPreference::Reduced`.
- [ ] [serial] r[hidpi_spring_motion.sim_receipts] Add deterministic `rats-sim` frame-stepping fixtures and checked BLAKE3 trajectory receipts covering 120 Hz, 60 Hz, stalled-frame sub-stepping, mid-flight retargeting, and reduced motion.
- [ ] [parallel] r[hidpi_spring_motion.sim_receipts.scenario] Verify mid-flight retargeting replay produces byte-identical BLAKE3 receipts and a jitter probe fails naming the first diverging frame.

## Phase 3: `rats-iced` Wayland Layer-Shell Adapter Contract

- [ ] [serial] r[rats_iced_layer_shell.pure_contract] Add pure `ratcore::layer_shell` (`LayerSurfaceSpec`, `LayerPlane`, `AnchorEdges`, `ExclusiveZone`, `KeyboardInteractivity`, `PresentationCadence`, `LayerShellDiagnostic`) with deterministic validation.
- [ ] [parallel] r[rats_iced_layer_shell.pure_contract.scenario] Test `ExclusiveZone::Pixels(32)` with `AnchorEdges::NONE` fails with `LayerShellDiagnostic::ExclusiveZoneRequiresEdgeAnchor` and `cargo xtask hygiene` confirms zero Wayland/Iced deps in `ratcore`.
- [ ] [serial] r[rats_iced_layer_shell.adapter_and_facade] Create `iced/crates/iced-layer-shell`, add it to root `Cargo.toml`, and re-export `pub use iced_layer_shell;` from `iced/crates/rats-iced/src/lib.rs` while keeping `rats-iced` a zero-type facade.
- [ ] [parallel] r[rats_iced_layer_shell.adapter_and_facade.scenario] Probe placing a struct directly in `iced/crates/rats-iced/src/lib.rs` fails `cargo xtask hygiene`.
- [ ] [serial] r[rats_iced_layer_shell.smithay_zero_copy_contract] Implement `zwlr_layer_shell_v1` configure/ack, `wp_fractional_scale_manager_v1` sync, and zero-copy WGPU Wayland surface presentation in `iced-layer-shell`, plus bounded Linux Wayland / `tile-wayland-smithay-adapter` native smoke.
- [ ] [parallel] r[rats_iced_layer_shell.smithay_zero_copy_contract.scenario] Run bounded Wayland layer-shell smoke mounting `Top` bar + `Overlay` HUD surfaces for >= 12 paced frames and emit validated native-smoke receipt.
- [ ] [serial] r[rats_iced_layer_shell.graceful_fallback] Implement typed `LayerShellDiagnostic::ProtocolUnavailable` capability negotiation when `zwlr_layer_shell_v1` is absent.
- [ ] [parallel] r[rats_iced_layer_shell.graceful_fallback.scenario] Test registry negotiation without `zwlr_layer_shell_v1` returns `Err(LayerShellDiagnostic::ProtocolUnavailable { protocol: "zwlr_layer_shell_v1" })` without panic.

## Phase 4: Closeout & Verification

- [ ] [serial] r[onix_six_pack_tokens.catalog_parity] Update `docs/renderer-parity-matrix.md` and `docs/package-inventory.tsv` for `iced-layer-shell`, run `cargo test -p ratcore -p rats-sim -p iced-widgets -p iced-layer-shell -p rats-iced`, `cargo fmt --check`, `cargo xtask hygiene`, and Cairn validation gates.
