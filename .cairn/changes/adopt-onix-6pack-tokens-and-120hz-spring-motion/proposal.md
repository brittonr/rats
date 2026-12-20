## Why

Onix's desktop, terminal, browser, and mobile surfaces need a single hardware-grade visual and motion foundation that outperforms macOS/iOS/iCloud in clarity, responsiveness, and visual determinism. Today, `ratcore::theme_tokens` (`themes/rats-theme-tokens.ncl` and `ratcore/src/palette/`) validates a smaller v1 semantic token set and three generic density profiles (`compact`, `comfortable`, `touch`), while Tile (`config/themes/onix-packs.ncl`), `onix-core` (`design-tokens.ncl`), and `rex-android` (`ThemePackRegistry`) already converge on the canonical 6-pack WCAG 2.1 Onix hardware theme catalog (`op-xy`, `op-1-field`, `braun-tp1`, `e-ink-focus`, `kanagawa`, `tokyo-night`) with full ANSI-16 terminal palettes, seven contrast-harmonized Canario host-space accents, and `compact`/`studio`/`zen` density modes. Keeping Rats on a separate token set guarantees color, contrast, and typography drift between OS chrome and Rats applications.

Motion and rendering precision have two parallel gaps. First, `ratcore::motion_twos` provides the opt-in 12-pose-per-second on-twos clock, but lacks a continuous 120 Hz critically-damped harmonic spring model and fractional HiDPI physical-pixel layout snapping invariants, leaving `iced-widgets` without deterministic ProMotion-grade motion or subpixel-free borders across fractional scale factors (`1.25x`, `1.5x`, `1.75x`, `2.25x`). Second, `rats-iced` currently exposes only `iced-widgets` and `iced-splat` for regular windows and lacks a Wayland layer-shell (`zwlr_layer_shell_v1`) surface adapter contract so `tile-wayland-smithay-adapter` can host `rats-iced` HUD, status bar, command palette, and overlay surfaces at 120 Hz with zero-copy GPU presentation.

`complete-core-ten-headless-and-input-authority` and `build-rats-sim-deterministic-harness` establish the thin-adapter discipline and deterministic simulation harness required to verify tokens, fractional HiDPI layout, and 120 Hz spring trajectories without ambient clocks or renderer leakage into `ratcore`.

## What Changes

- Unify `themes/rats-theme-tokens.ncl`, `ratcore::theme_tokens` (`ratcore/src/palette/`), and `ratcore::generated_theme_tokens` with Tile's canonical 6-pack WCAG 2.1 Onix hardware catalog (`op-xy`, `op-1-field`, `braun-tp1`, `e-ink-focus`, `kanagawa`, `tokyo-night`) with byte-for-byte hex parity, full ANSI-16 palettes (`terminal` + `terminal_bright` + `cursor`/`cursor_text`), opposite-mode pairing, seven Canario host-space accents (`britton-desktop`, `aspen3`, `aspen1`, `aspen2`, `britton-air`, `instantfill-vm`, `cproof-brittonr`), `Berkeley Mono` + humanist sans typography scale, and Onix density modes (`compact`, `studio`, `zen`), projected into `iced-widgets::theme`, Subwayrat, and Meteorite.
- Add pure fractional HiDPI layout-snapping helpers and zero-subpixel-blur/zero-layout-shift invariants in `ratcore::theme_tokens` and `iced-widgets`, verified across scale factors `1.0`, `1.25`, `1.5`, `1.75`, `2.0`, `2.25`, and `3.0`.
- Add 120 Hz critically-damped spring motion parameters and fixed-timestep solver primitives (`dt_us = 8_333` at 120 Hz, `16_667` at 60 Hz, `damping_ratio = 1.0`, explicit reduced-motion instant settle) to `ratcore::motion_twos` and wire them into `iced-widgets`, backed by deterministic `rats-sim` frame-stepping BLAKE3 receipts.
- Add a pure declarative layer-shell surface contract in `ratcore` and a new Wayland layer-shell adapter crate `iced/crates/iced-layer-shell` re-exported through the zero-type `rats-iced` facade (`iced/crates/rats-iced`), specifying the `zwlr_layer_shell_v1` surface lifecycle, anchors, exclusive zones, keyboard interactivity, fractional scale binding, and zero-copy GPU presentation contract for `tile-wayland-smithay-adapter`.

## Out of Scope

- Replacing or removing the existing 12 fps on-twos motion treatment in `ratcore::motion_twos`; the 120 Hz spring clock is an explicit sibling profile.
- Adding Wayland, Smithay, DRM, or Iced dependencies to `ratcore`, `rats-sim`, Subwayrat, or Meteorite crates.
- Implementing the five OS HUD/continuity UI primitives themselves (those belong to the downstream change `add-onix-hud-and-continuity-primitives`).
- Claiming macOS ProMotion, Windows, or iOS native presentation without matching direct host runtime receipts.
- Procedural 4K wallpaper shader rendering or daemon-owned runtime theme persistence (owned by `tile-daemon` in `OnixResearch/tile`).

## Impact

- **Files**: `themes/rats-theme-tokens.ncl`, `ratcore/src/palette/`, `ratcore/src/generated/theme/`, `ratcore/src/motion_twos.rs`, new `ratcore/src/layer_shell.rs` (pure descriptor/layout contract), `iced/crates/iced-widgets/src/theme.rs` and motion/layout helpers, new `iced/crates/iced-layer-shell/`, `iced/crates/rats-iced/src/lib.rs`, `subwayrat/` theme projections, `meteorite/` CSS token exports, root `Cargo.toml`, `xtask/` theme/parity/hygiene checks, and `docs/renderer-parity-matrix.md`.
- **Dependencies**: `ratcore` remains zero-renderer pure Rust; `iced-layer-shell` depends on `ratcore`, `iced`, and Wayland layer-shell protocol bindings isolated behind the Iced stack; `rats-iced` remains a pure re-export facade.
- **Evidence**: WCAG 2.1 contrast and cross-catalog 6-pack hex parity receipts, fractional HiDPI snapping unit/property tests, deterministic `rats-sim` 120 Hz spring frame-stepping BLAKE3 receipts, `cargo xtask hygiene` boundary checks, and bounded `zwlr_layer_shell_v1` Wayland compositor smoke receipts on Linux Wayland / `tile-wayland-smithay-adapter`.
