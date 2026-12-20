# Rats Iced Wayland Layer-Shell Specification Delta

## Purpose

Defines the pure declarative layer-shell surface contract in `ratcore::layer_shell` and the Wayland `zwlr_layer_shell_v1` zero-copy GPU adapter crate `iced/crates/iced-layer-shell` re-exported via `rats-iced` so `tile-wayland-smithay-adapter` can host `rats-iced` HUD, bar, and overlay surfaces at 120 Hz.

## ADDED Requirements

### Requirement: Pure declarative layer-shell surface contract in `ratcore`

r[rats_iced_layer_shell.pure_contract] `ratcore::layer_shell` MUST define renderer-free declarative layer-shell surface descriptors (`LayerSurfaceSpec`, `LayerPlane::{Background, Bottom, Top, Overlay}`, `AnchorEdges`, `ExclusiveZone`, `KeyboardInteractivity::{None, Exclusive, OnDemand}`, `OutputSelector`, `PresentationCadence::{Hz60, Hz120, Adaptive}`, and `LayerShellDiagnostic`) with deterministic validation rejecting invalid sizes, conflicting exclusive-zone/anchor combinations, or out-of-range fractional scales, without adding any Wayland, Smithay, DRM, or Iced dependency to `ratcore`.

#### Scenario: Invalid exclusive zone without edge anchor is rejected in pure `ratcore`

r[rats_iced_layer_shell.pure_contract.scenario]
- GIVEN a `LayerSurfaceSpec` declaring `ExclusiveZone::Pixels(32)` with `AnchorEdges::NONE`
- WHEN `LayerSurfaceSpec::validate` runs
- THEN it MUST fail with `LayerShellDiagnostic::ExclusiveZoneRequiresEdgeAnchor` and `cargo xtask hygiene` MUST confirm zero Wayland or Iced crates in `ratcore`'s dependency graph.

### Requirement: `iced-layer-shell` adapter crate behind the zero-type `rats-iced` facade

r[rats_iced_layer_shell.adapter_and_facade] The Wayland `zwlr_layer_shell_v1` adapter MUST live in `iced/crates/iced-layer-shell` (a `public-library` workspace member), MUST be re-exported by `iced/crates/rats-iced` (`pub use iced_layer_shell;`) without adding any type, function, trait, or macro definition to `rats-iced`, and MUST bind `zwlr_layer_shell_v1` configure/ack, `wp_fractional_scale_manager_v1` scale updates, and `wl_surface` frame callbacks directly to Iced's WGPU/Wayland surface presentation path.

#### Scenario: Facade hygiene rejects types placed directly in `rats-iced`

r[rats_iced_layer_shell.adapter_and_facade.scenario]
- GIVEN a probe defining a struct `LayerSurfaceAdapter` directly in `iced/crates/rats-iced/src/lib.rs`
- WHEN `cargo xtask hygiene` runs
- THEN it MUST fail naming `rats-iced` and the forbidden facade item.

### Requirement: Zero-copy 120 Hz presentation contract with `tile-wayland-smithay-adapter`

r[rats_iced_layer_shell.smithay_zero_copy_contract] `iced-layer-shell` MUST document and enforce the zero-copy GPU presentation handshake with `tile-wayland-smithay-adapter`: WGPU renders directly into a Wayland surface backed by DMA-BUF / EGL-Wayland swapchain buffers (zero CPU readback on the presentation path), commits aligned to compositor `wl_surface::frame` pacing at up to 120 Hz (`8_333 us` budget), and synchronizes `HiDpiScale` and viewport buffer scale on every compositor configure event before submitting the next frame.

#### Scenario: Wayland compositor smoke proves configure-to-present handshake without CPU readback

r[rats_iced_layer_shell.smithay_zero_copy_contract.scenario]
- GIVEN a Linux Wayland session hosted by `tile-wayland-smithay-adapter` (or compliant `zwlr_layer_shell_v1` compositor) mounting a `Top` bar surface and an `Overlay` HUD surface via `iced-layer-shell`
- WHEN the bounded native smoke mounts both surfaces, processes one configure and one fractional-scale change event, renders at least 12 paced frames, and exits cleanly
- THEN it MUST emit a validated Wayland native-smoke receipt recording protocol version, zero-copy surface mode, observed scale factor, and frame-pacing metrics, and MUST classify that receipt separately from `rats-sim` evidence.

### Requirement: Graceful fallback when `zwlr_layer_shell_v1` is absent

r[rats_iced_layer_shell.graceful_fallback] When a host Wayland compositor does not advertise `zwlr_layer_shell_v1` (or runs under X11/non-Wayland), `iced-layer-shell` MUST return a typed `LayerShellDiagnostic::ProtocolUnavailable` before surface creation and MUST NOT panic, abort, or silently claim layer-shell placement.

#### Scenario: Missing `zwlr_layer_shell_v1` global returns typed diagnostic

r[rats_iced_layer_shell.graceful_fallback.scenario]
- GIVEN a Wayland registry snapshot advertising `wl_compositor` and `xdg_wm_base` without `zwlr_layer_shell_v1`
- WHEN `iced-layer-shell` negotiates surface capabilities
- THEN it MUST return `Err(LayerShellDiagnostic::ProtocolUnavailable { protocol: "zwlr_layer_shell_v1" })` deterministically.
