## Context

- `ratcore::theme_tokens` (`ratcore/src/palette/core.rs`) validates Nickel-authored theme tokens (`themes/rats-theme-tokens.ncl`) and checked-in generated projections (`ratcore/src/generated/theme/tokens.rs` and `adaptive.rs`), while `iced-widgets::theme` (`iced/crates/iced-widgets/src/theme.rs`) performs checked projections into Iced-owned `Color`, `Border`, and `Shadow` values.
- Tile's `config/themes/onix-packs.ncl` defines the fleet-canonical 6-pack hardware theme catalog (`op-xy`, `op-1-field`, `braun-tp1`, `e-ink-focus`, `kanagawa`, `tokyo-night`) with strict WCAG 2.1 contrast floors (`ink.primary` on `surface.canvas >= 7.0` AAA, `ink.muted` on `surface.canvas >= 4.5` AA, `accent.primary` on `surface.canvas >= 3.5`, and all seven Canario `host_spaces.*` on `surface.panel >= 3.0`), opposite-mode pairs, ANSI-16 terminal palettes, and `compact`/`studio`/`zen` density modes.
- `ratcore::motion_twos` (`ratcore/src/motion_twos.rs`) currently models the default-off 12 fps pose clock with explicit caller-supplied elapsed time and reduced-motion instant settle; it owns no ambient clock or renderer effects.
- `iced/crates/rats-iced/src/lib.rs` is a curated facade that re-exports `public-library` Iced stack crates (`iced_splat`, `iced_widgets`) and defines no types, functions, traits, or macros of its own.
- `tile-wayland-smithay-adapter` hosts Wayland compositor surfaces on Linux and needs a deterministic `zwlr_layer_shell_v1` surface adapter contract to present `rats-iced` HUDs, status bars, and overlays at 120 Hz without extra framebuffer copies.

## Decisions

### 1. Single-source 6-pack catalog with byte-for-byte hex parity to Tile

**Choice:** Extend `themes/rats-theme-tokens.ncl` and `ratcore::theme_tokens` to carry the full 6-pack Onix catalog (`op-xy` default, `op-1-field`, `braun-tp1`, `e-ink-focus`, `kanagawa`, `tokyo-night`), including all surface/ink/accent roles, ANSI-16 (`terminal` + `terminal_bright` + `cursor`/`cursor_text`), opposite-mode pairs, seven Canario host-space accents, typography scale (`Berkeley Mono` monospace + humanist sans UI family with explicit logical sizes, line heights, and tabular-numeral flag), and Onix density profiles (`compact`, `studio`, `zen`). Keep existing required semantic roles (`primary`, `secondary`, `background`, `surface`, `text`, `text-muted`, `success`, `warning`, `error`) mapped losslessly from each pack so existing Core 10 widgets remain backward compatible.

**Rationale:** Byte-for-byte parity with Tile's `config/themes/onix-packs.ncl` eliminates drift across Wayland/Noctalia shells, `rats-iced` native HUDs, Subwayrat TUI, Meteorite DOM, and `rex-android` without duplicating color definitions in renderer crates.

### 2. WCAG 2.1 contrast validation in both Nickel and Rust

**Choice:** Enforce the exact four WCAG 2.1 relative-luminance invariants (`ink.primary/surface.canvas >= 7.0`, `ink.muted/surface.canvas >= 4.5`, `accent.primary/surface.canvas >= 3.5`, and every `host_spaces.*/surface.panel >= 3.0`) in both `themes/rats-theme-tokens.ncl` and `ratcore::theme_tokens::contrast::validate_authored_contrast`, failing closed with `ThemeIssueCode::InsufficientContrast` whenever any pack regresses.

**Rationale:** Dual validation catches drift at Nickel evaluation time and guarantees Rust callers cannot accept unverified runtime packs.

### 3. Integer-microsecond fixed-step critically-damped spring solver in `ratcore::motion_twos`

**Choice:** Add a pure `SpringProfile` and `SpringState` solver inside `ratcore::motion_twos` alongside the existing 12 fps `MotionComponent`/`PoseBudget` API. Presets (`HudSnap`, `SheetSlide`, `PillPulse`, `ScrubSettle`) declare `stiffness`, `damping_ratio = 1.0` (critically damped, zero overshoot), `mass`, `settle_epsilon`, and target frame step (`FRAME_BUDGET_120HZ_US = 8_333`, `FRAME_BUDGET_60HZ_US = 16_667`). Callers step springs by explicit `dt_us: u32` (clamped or sub-stepped deterministically to avoid numerical blow-up on stalled frames) and supply `MotionPreference::{FullSpring, OnTwos, Reduced}`; `Reduced` snaps directly to the target on step 0.

**Rationale:** Fixed-step pure integration keeps `ratcore` free of `Instant::now()`, guarantees byte-identical trajectories across x86_64/arm64/wasm32 in `rats-sim`, and achieves Apple ProMotion-grade responsiveness without rubber-band overshoot.

### 4. Fractional HiDPI physical-pixel snapping invariants

**Choice:** Add pure `HiDpiScale` (explicit rational/milliscale representation such as `1000`, `1250`, `1500`, `1750`, `2000`, `2250`, `3000`) and snapping helpers (`snap_physical_px`, `snap_hairline_px`, `snap_rect_px`) in `ratcore::theme_tokens`, consumed by `iced-widgets` before emitting `Border`, padding, and layout constraints. Hairlines always snap to at least `1` physical pixel (`>= 1 / scale` logical px), container edges round consistently so sibling edges share exact physical boundaries with zero 1 px seams, and changing scale factor preserves relative layout order and non-overlap invariants.

**Rationale:** Fractional Wayland scaling (`1.25x`, `1.5x`, `1.75x`, `2.25x`) is notorious on Linux desktops for blurry 1 px borders and jittering layouts; solving snapping in pure integer milliscale math guarantees zero subpixel blur and zero layout shift across all `iced-widgets` surfaces.

### 5. `iced-layer-shell` child crate behind the zero-type `rats-iced` facade

**Choice:** Define the pure, renderer-free `LayerSurfaceSpec` (`Layer`, `AnchorEdges`, `ExclusiveZone`, `KeyboardInteractivity`, `OutputBinding`, `SurfaceScale`, `PresentationCadence`, and validation diagnostics) in `ratcore::layer_shell`. Implement the Wayland `zwlr_layer_shell_v1` + zero-copy GPU surface adapter in a new crate `iced/crates/iced-layer-shell` and re-export it from `iced/crates/rats-iced` (`pub use iced_layer_shell;`). Keep all `wayland-client`, `sctk`, `wgpu`/dmabuf, and Iced runtime dependencies confined to `iced-layer-shell`.

**Rationale:** Respects `rats-iced`'s strict zero-type facade rule and `ratcore`'s zero-renderer boundary while giving `tile-wayland-smithay-adapter` a clean, typed contract to host 120 Hz HUDs and overlays with zero-copy GPU presentation and graceful non-layer-shell fallback.

## Authority Boundaries

- `themes/rats-theme-tokens.ncl` and `ratcore::theme_tokens` own the 6-pack catalog, contrast validation, typography scale, density metrics, and HiDPI snapping math, keeping `ratcore` 100% pure, zero-IO, and free of Wayland, Iced, Tokio, Iroh, Molten, and Aspen runtime dependencies (downstream Aspen fabric projections in `add-onix-hud-and-continuity-primitives` bind strictly in thin shell/adapter layers).
- `ratcore::motion_twos` owns both the 12 fps on-twos pose clock and the 120 Hz critically-damped spring math; callers own frame clocks and display vsync callbacks.
- `ratcore::layer_shell` owns declarative layer-shell surface descriptors and validation; `iced-layer-shell` owns Wayland protocol binding, `zwlr_layer_shell_v1` configure/ack handling, and GPU presentation; `tile-wayland-smithay-adapter` owns compositor scheduling, output hotplug, and scanout.
- `rats-iced` owns only public crate re-exports and defines zero types or functions.

## Non-Claims

- No claim of macOS Metal/ProMotion, Windows DirectComposition, or iOS UIKit presentation until direct host receipts exist.
- Deterministic `rats-sim` frame-stepping receipts prove pure spring and layout math only; they do not satisfy Wayland compositor runtime or GPU scanout evidence cells.
- Terminal (`subwayrat`) and browser (`meteorite`) stacks consume the 6-pack tokens, ANSI-16/CSS projections, and density metrics, but do not implement `zwlr_layer_shell_v1` or 120 Hz GPU scanout.

## Failure and Rollback

- If any 6-pack color edit violates WCAG 2.1 contrast floors or drifts from Tile's canonical hex values, `cargo xtask check` fails closed before generated Rust/CSS artifacts are updated.
- If a Wayland compositor does not advertise `zwlr_layer_shell_v1` (or `wp_fractional_scale_manager_v1`), `iced-layer-shell` returns a typed `LayerShellDiagnostic::ProtocolUnavailable` so the host falls back cleanly to a standard xdg-toplevel window or integer scale `1.0`/`2.0` without panicking.
- If a display runs at 60 Hz or drops a frame (`dt_us > 16_667`), the spring solver clamps and sub-steps deterministically at `8_333 us` increments so springs still converge smoothly without numerical instability or overshoot.
