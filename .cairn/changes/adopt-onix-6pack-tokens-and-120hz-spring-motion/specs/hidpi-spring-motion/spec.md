# HiDPI and 120 Hz Spring Motion Specification Delta

## Purpose

Defines fractional HiDPI physical-pixel layout snapping invariants (zero subpixel blur and zero layout shift) and 120 Hz ProMotion-grade critically-damped harmonic spring motion in `ratcore::motion_twos` and `iced-widgets`, backed by deterministic `rats-sim` frame-stepping receipts.

## ADDED Requirements

### Requirement: Fractional HiDPI physical-pixel snapping with zero subpixel blur

r[hidpi_spring_motion.fractional_hidpi_snapping] `ratcore::theme_tokens` MUST provide pure integer milliscale (`HiDpiScale`) physical-pixel snapping primitives (`snap_physical_px`, `snap_hairline_px`, `snap_rect_px`) covering scale factors `1.0`, `1.25`, `1.5`, `1.75`, `2.0`, `2.25`, and `3.0`, guaranteeing that every snapped coordinate maps to an exact integer physical pixel, every hairline renders at `>= 1` physical pixel, and adjacent snapped containers share exact edge coordinates with zero 1 px gap or overlap; `iced-widgets` MUST apply these snapping helpers to borders, dividers, bars, and overlay frames.

#### Scenario: Adjacent panels at 1.25x and 1.75x scale have zero seam or subpixel blur

r[hidpi_spring_motion.fractional_hidpi_snapping.scenario]
- GIVEN two horizontally adjacent panels and a 1 logical-px hairline divider laid out at scales `1.25` (`1250` milliscale) and `1.75` (`1750` milliscale)
- WHEN `snap_rect_px` and `snap_hairline_px` compute their snapped logical bounds
- THEN multiplying every returned coordinate and hairline width by the scale factor MUST yield exact integers with `left.right_px == divider.left_px`, `divider.right_px == right.left_px`, and `divider.width_px >= 1`.

### Requirement: Zero layout shift across scale and density transitions

r[hidpi_spring_motion.zero_layout_shift] Changing `HiDpiScale` or transitioning between settled layout states MUST preserve element ordering, non-overlapping sibling bounds, and bounded visual-geometry invariants without cumulative rounding drift across repeated frames or resize cycles.

#### Scenario: Repeated scale round-trips produce identical snapped geometry

r[hidpi_spring_motion.zero_layout_shift.scenario]
- GIVEN a chrome bar layout computed at `1.0x`, transitioned through `1.5x` -> `2.25x` -> `1.25x` -> `1.0x`
- WHEN snapped rectangles are compared before and after the round-trip
- THEN the final snapped geometry MUST match the initial `1.0x` geometry byte for byte with zero sibling overlap at every intermediate scale.

### Requirement: 120 Hz critically-damped spring model in `ratcore::motion_twos`

r[hidpi_spring_motion.spring_solver] `ratcore::motion_twos` MUST extend its pure caller-clocked motion API (without removing or altering the 12 fps on-twos pose clock) with critically-damped harmonic spring primitives (`SpringProfile`, `SpringState`, `MotionPreference::{FullSpring, OnTwos, Reduced}`, `FRAME_BUDGET_120HZ_US = 8_333`, `FRAME_BUDGET_60HZ_US = 16_667`) that use deterministic fixed-step integration, guarantee zero overshoot when `damping_ratio == 1.0`, settle cleanly to exact target value within `settle_epsilon`, snap immediately to target on step 0 under `MotionPreference::Reduced`, and never read any ambient system clock.

#### Scenario: Critically-damped spring converges monotonically with zero overshoot at 120 Hz

r[hidpi_spring_motion.spring_solver.scenario]
- GIVEN a `SpringState` starting at `0.0` with target `1.0` under the critically-damped `HudSnap` profile (`damping_ratio = 1.0`)
- WHEN stepped repeatedly by `dt_us = 8_333` microseconds until settled
- THEN every intermediate position MUST satisfy `0.0 <= pos <= 1.0` (zero overshoot), positions MUST be monotonically non-decreasing, the settled state MUST equal exact `1.0` with `velocity == 0.0`, and under `MotionPreference::Reduced` a single step MUST yield exact `1.0` immediately.

### Requirement: Deterministic `rats-sim` frame-stepping receipts for spring and HiDPI motion

r[hidpi_spring_motion.sim_receipts] `rats-sim` MUST run deterministic frame-stepping fixtures covering 120 Hz (`8_333 us`), 60 Hz (`16_667 us`), stalled-frame sub-stepping (`50_000 us`), mid-flight target retargeting (preserving continuous velocity with zero discontinuity), and reduced-motion bypass across `ratcore::motion_twos` and `iced-widgets` state adapters, emitting checked BLAKE3 trajectory receipts classified strictly as deterministic-simulation evidence.

#### Scenario: Retargeting mid-flight reproduces identical BLAKE3 receipt across replays

r[hidpi_spring_motion.sim_receipts.scenario]
- GIVEN a `rats-sim` 120 Hz fixture that opens an overlay at frame 0, retargets to closed at frame 6, and steps through settle
- WHEN the fixture runs twice from identical inputs
- THEN both runs MUST emit byte-identical BLAKE3 trajectory hashes, velocity at frame 6 MUST remain continuous across the retarget, and a probe injecting a non-deterministic jitter MUST fail closed naming the first diverging frame.
