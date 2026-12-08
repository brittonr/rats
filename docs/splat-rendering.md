# Splat rendering

Renderer-neutral splat support for Gaussian scenes and triangle meshes. The
shared crate is `splat/crates/splat-core`; `subwayrat/crates/rat-splat` is the
Ratatui view. Iced (`iced-splat`), Dioxus (`met-splat`) and the GPU work remain
open on the tracking issues (#30–#34).

## Layout

| Crate | Role | Status |
| --- | --- | --- |
| `splat-core` | Scene types, loaders, exporters, per-primitive sort, CPU rasterizers | implemented, preview |
| `rat-splat` | Half-block Ratatui view, typed orbit camera, checked `rat-image` presentation for Kitty, iTerm2 and Sixel | implemented, preview |
| `iced-splat` | Iced image view over the CPU raster; tiny-skia and headless goldens | implemented, preview |
| `met-splat` | Dioxus canvas: WebGL2 instanced quads, worker sort, Canvas 2D fallback | implemented, preview |

`splat-core` has no renderer, runtime, clock, environment or filesystem
coupling. Every loader takes bytes; renderers take a scene, camera, viewport and
options. It builds for `wasm32-unknown-unknown` with no platform dependencies
beyond `flate2`'s pure-Rust backend.

## Scene model

`SplatScene` holds one or more `PrimitiveSet` values:

- `Gaussians(Vec<Gaussian>)` — position, linear scale, normalized `(x, y, z, w)`
  quaternion, opacity in `[0, 1]`, display-referred linear RGB, and optional
  `ShCoefficients` for rest degrees 1–3.
- `SoftTriangles(Vec<SoftTriangle>)` — three world vertices, window exponent
  `sigma`, opacity, colour and the same optional rest SH.
- `Mesh(TriangleMesh)` — indexed vertices with RGBA colours, optional per-face
  colours, drawn through a depth buffer.

`SceneCapabilities` reports `needs_sort`, `needs_blending`, `has_opaque_mesh`
and the highest `max_sh_degree`; backend signatures take the scene and never
match on every primitive variant themselves.

### Spherical harmonics

`ShCoefficients` stores channel-major 3DGS `f_rest_*` values in basis-major
form. Degree 1 uses 3 values per channel, degree 2 uses 8 and degree 3 uses 15.
The standard real-SH basis is evaluated on the CPU per view direction pointing
from the camera to the primitive. `shade_capped` exposes a quality cap;
`RenderOptions::max_sh_degree` defaults to 3. The degree-0 term stays in
`Gaussian::color` (`0.5 + C0 * dc`).

PLY loads and writes `f_rest_0..44` when any Gaussian has rest coefficients.
SPLAT and SPZ have no rest storage, so exporting a scene with higher SH returns
`SplatError::Unsupported` instead of silently dropping the term. The SPZ loader
keeps refusing degree > 0.

## Loaders

All loaders enforce `LoadLimits` (input bytes, decompressed bytes, primitives,
vertices, faces, header bytes) before allocation and return `SplatError`.
Out-of-range face indices and non-finite transforms are typed errors.

| Format | Conventions | Notes |
| --- | --- | --- |
| PLY | Binary little-endian or ASCII. Gaussian properties `x/y/z`, `scale_0..2` (log), `rot_0..3` (`w, x, y, z`), `opacity` (logit), `f_dc_0..2` (SH DC). Mesh properties `x/y/z`, `red/green/blue[/alpha]`, `face` element with `vertex_indices`. | Triangles only; face colours are read when present. |
| `.splat` | 32-byte records: three `f32` position, three `f32` log-scale, four `u8` RGBA, four `u8` quaternion `(x, y, z, w)` decoded as `byte / 127.5 - 1`. | No signature; callers must pass `SplatFormat::Splat`. |
| `.spz` | Gzip-wrapped Niantic version 2: 24-bit fixed-point positions, `u8` alpha, `u8` SH-DC colours (`(byte/255 - 0.5) / 0.15`), `u8` log scales (`byte/16 - 10`), `u8` rotation x/y/z with reconstructed w. | Degree 0 only. Version 3 packed rotations and version 4 plaintext headers return `Unsupported`. |
| OFF / COFF | Text `OFF`/`COFF`, one record per line, optional 3/4 colour components on vertices and faces; colour values over one are treated as `[0, 255]`. | Triangles only. |

Gaussian colour conversion is `rgb = 0.5 + 0.28209479 * SH_DC`; opacity is
`1 / (1 + exp(-logit))`; scales are exponentiated.

## Sorting

`sort_scene(scene, camera)` returns one `SortOrder` per set. Gaussians sort by
view depth; soft triangles sort by centroid view depth. Both use a stable,
two-pass 16-bit radix sort over `quantize_depth(depth, near, far)`; equal keys
keep submission order, matching a naive `(key, index)` comparison sort. Opaque
meshes return `Submission` and are never sorted — the rasterizer's depth buffer
resolves them.

## Level of detail

`select_lod(scene, camera, viewport, options)` is the CPU culling and budget
policy. It keeps the blended primitives with the largest projected
contribution, then re-sorts the survivors front to back by the same quantized
depth key as `sort_scene`. Ties keep the lower `(set, index)` pair. Opaque
meshes keep submission order and do not consume the blended budget.

`LodOptions` controls the global `max_primitives`, `min_opacity`,
`min_radius_pixels` and viewport culling. `LodSelection` reports per-set
`submitted`, `opacity_culled`, `size_culled`, `frustum_culled`,
`invalid_culled` and `budget_dropped` counts. `RenderOptions::lod` is `None` by
default; when set, the raster uses the selection instead of the full sort.

| Target | Cap | Derivation |
| --- | --- | --- |
| `Terminal` | 16,384 | four splats per pixel of an 80x48 half-block raster, rounded |
| `Web` | 1,048,576 | about one splat per two pixels of a 1920x1080 canvas |
| `Desktop` | 5,000,000 | the 5M-splat acceptance fixture in #33 |

The target profiles use a 2 px size floor. The EWA projection's 0.3 low-pass
term gives even a point-sized Gaussian a three-sigma radius near 1.64 px, so a
lower floor would never cull a Gaussian.

These are deterministic feed caps, not measured frame-time claims. The CPU
observation below now includes the 5M-splat slice: `select_lod` with the
Desktop profile has a 1,134,080 us median (p95 1,575,725 us), and a full
LOD frame exceeds the five-second per-sample bound at both 80x48 (5.286 s
observed) and 400x120 (5.755 s observed). The 5M CPU path is therefore
measured and outside any interactive frame budget; #33's LOD performance
criterion stays open until a GPU-rasterized 5M frame receipt exists.

## CPU rasterizers

`render_scene(scene, camera, viewport, options)` produces `RgbaImage`.

- Blended path: front-to-back alpha compositing. Gaussians use an EWA
  projection of `R diag(scale²) Rᵀ` with the perspective Jacobian and a 0.3
  low-pass term; soft triangles use the public `SoftTriangleWindow`, which
  returns `max(0, φ(p) / φ(incenter))^σ` with φ the negative
  minimum-distance-to-edge field. Coverage is 1 at the incenter, 0 on the
  edges and outside, and is invariant under uniform scale and winding.
- Opaque path: edge-function scanline rasterization with near-plane clipping
  and a per-pixel depth buffer. Mesh vertices are world space and transform
  into view space before clipping, so camera orbit and zoom move the mesh.
  Equal depths are broken by a triangle-content hash, so interpenetrating and
  coplanar triangles resolve identically in any submission order.
- Output is byte-stable for a fixed scene, camera, viewport and options.
  Blended sets composite in scene order; opaque sets write opaque coverage.
  Mixed scenes composite in set order rather than depth-testing blended layers
  against meshes.

## Fixtures and goldens

`fixture` provides seeded, clock-free scenes: `tiny_gaussians`,
`shaded_gaussians` (fixed degree 1/2/3 SH literals), `tiny_triangles`,
`pixel_art_grid`, scalable `gaussian_cloud` and `soft_triangle_cloud`, and
`triangle_mesh`. `triangle_mesh` accepts grids up to
`TRIANGLE_MESH_MAX_GRID` (1024), so `triangle_mesh(3, 1001)` is the
2,000,000-triangle benchmark scene without a checked-in capture. No large
captures are checked in. Exporters round-trip the same scenes through PLY,
SPLAT, SPZ and OFF/COFF.

Golden PNGs and half-block buffer snapshots are checked in under
`tests/goldens/` and refreshed explicitly:

```sh
SPLAT_BLESS=1 cargo test -p splat-core --test golden --offline
SPLAT_BLESS=1 cargo test -p rat-splat --offline
cargo test -p splat-core -p rat-splat --offline
```

### Scene licence and provenance

Every scene and checked-in image in this tree is generated in-repo by this
workspace's MIT-licensed code. No scene asset is downloaded, captured from a
device, converted from a training run, or copied from another repository. The
only binary files under `splat/`, `subwayrat/crates/rat-splat/`,
`iced/crates/iced-splat/` and `meteorite/crates/met-splat/` are the four golden
PNGs listed below; `splat-core/tests/scene_licence.rs` walks those trees and
refuses any other scene or image file.

| Artifact | Generator | Producing test or example |
| --- | --- | --- |
| `mesh-grid-48x48.png` | `fixture::triangle_mesh(3, 4)` | `splat-core/tests/golden.rs::opaque_mesh_golden` |
| `pixel-art-gaussians-48x48.png` | `fixture::pixel_art_grid(7)` | `splat-core/tests/golden.rs::blended_pixel_art_golden` |
| `shaded-gaussians-32x32.png` | `fixture::shaded_gaussians` | `splat-core/tests/golden.rs::shaded_gaussian_golden` |
| `soft-triangles-32x32.png` | `fixture::tiny_triangles` | `splat-core/tests/golden.rs::soft_triangle_golden` |
| terminal receipt frames | `gaussian_cloud(7, 96)`, `soft_triangle_cloud(7, 24)`, `triangle_mesh(7, 12)` | `rat-showcase --splat-receipt` |
| browser runtime frames | `gaussian_cloud(7, 96)`, `gaussian_cloud(7, 1_000_000)`, `soft_triangle_cloud(7, 96)`, `triangle_mesh(7, 12)` | `met-showcase` mounted in the browser harness |
| CPU/GPU benchmark scenes | `gaussian_cloud(7, 100k/1M/5M)`, `soft_triangle_cloud(11, 65_536)`, `triangle_mesh(3, 1001)` | `rat-splat/examples/splat_bench.rs`, `iced-splat/examples/gpu_triangle_receipt.rs` |

The generators are the seeded `splat_core::fixture` functions in
`splat/crates/splat-core/src/fixture.rs`; the seed and count are part of every
receipt's fixture line. The soft-triangle and mesh fixtures are synthetic
geometry, not reconstructions of a photographed scene.

The renderers are implemented from the papers' equations, not from their
repositories. No code is copied from any repository that carries the
Inria/MPII `LICENSE_GS.md` (`triangle-splatting`, `triangle-splatting2`,
`mesh-splatting`, `diff-triangle-rasterization`); those repositories are cited
for the window function, the `.off`/COFF and PLY conventions and reported
numbers only. Reference viewers with no licence file are not vendored.

## CPU benchmarks

`docs/generated/splat/benchmark-receipt.txt` is one local release-profile
observation of the CPU path, following the native protocol in
`docs/performance-evidence.md`: two warm-ups, nine direct samples, median and
p95 microseconds, a five-second sample timeout, and a semantic output hash
that must remain equal across all samples. Fixtures are generated in memory
from fixed seeds. The receipt's `semantic_hash` values are FNV-1a digests of
the ordered indices or RGBA output, so a code or fixture change makes the
checked run stale.

The measured viewports are `80x48` and `400x120` pixels for `render_scene`,
and `80x24` and `200x60` cells (`80x48` and `400x120` pixels) for the
`rat-splat` half-block frame. Camera state is the default orbit camera
(`z = 4`, 55 degree vertical field of view).

| Measurement | Median | p95 |
| --- | ---: | ---: |
| 100k Gaussian sort | 615 us | 715 us |
| 100k Gaussian raster, 80x48 | 50,678 us | 66,342 us |
| 100k Gaussian raster, 400x120 | 84,744 us | 90,547 us |
| 1M Gaussian sort | 10,817 us | 11,638 us |
| 1M Gaussian raster, 80x48 | 564,716 us | 682,342 us |
| 1M Gaussian raster, 400x120 | 738,180 us | 959,721 us |
| 64k soft-triangle sort | 447 us | 531 us |
| 64k soft-triangle raster, 80x48 | 35,327 us | 36,666 us |
| 64k soft-triangle raster, 400x120 | 102,182 us | 126,144 us |
| 64k soft-triangle half-block frame, 80x24 cells | 38,282 us | 40,571 us |
| 2M opaque triangle order (submission) | 1 us | 1 us |
| 2M opaque triangle raster, 80x48 | 121,484 us | 135,332 us |
| 2M opaque triangle raster, 400x120 | 135,925 us | 248,660 us |
| 1M Gaussian half-block frame, 80x24 cells | 607,478 us | 648,161 us |
| 1M Gaussian half-block frame, 200x60 cells | 787,561 us | 1,111,391 us |
| 5M Gaussian sort | 63,886 us | 199,589 us |
| 5M Gaussian LOD selection (Desktop profile) | 1,033,556 us | 1,408,267 us |

The opaque-mesh rows confirm that the mesh path performs no per-primitive
sort; the 1 us row is the `Submission` decision, not a measured raster. The
soft-triangle rows are the sorted blended path on `soft_triangle_cloud(11,
65_536)`: a 447 us centroid-depth sort, then the window-function raster at both
core viewports and an 80x24 half-block frame.

This receipt is one local observation and the host is shared with other build
lanes, so absolute times move between regenerations; the two-warm-up/nine-sample
protocol, semantic hashes, coverage counts and the 5M over-budget verdict are
the checked facts.

The 5M LOD selection keeps 4,999,671 of 5,000,000 primitives (329 dropped by
the 2 px size floor, none by opacity, frustum or budget), so the Desktop feed
cap does not reduce this scene: the LOD scan itself is the cost. The checked
receipt records both 5M LOD frame cells as `blocked-sample-timeout-5s` rather
than widening the bounded protocol. For comparison, the release GPU radix sort
of 5,000,000 keys is a separate single-run observation at 57.7 ms including
buffer construction and readback (see the GPU section), so even a GPU feed
generation is above a 60 Hz frame before rasterization.

These numbers are one local x86_64 Linux observation, not a performance
budget. They do not prove another CPU, build profile, terminal, browser, GPU,
or frame-rate target. This receipt is CPU-only: it points at the separate
`iced-splat` GPU tests for radix order parity and timings, points at
`gpu-receipt.txt` for the offscreen RADV triangle frames, and keeps WebP export
and SOG loading blocked because this workspace has no WebP encoder or decoder.

Re-run and check the receipt with:

```sh
bash tools/check-splat-bench.sh policy
bash tools/check-splat-bench.sh bench
```

`policy` validates the receipt shape and runs the fixture and receipt tests.
`bench` rebuilds the release example, takes a fresh run, normalizes only the
elapsed fields, and requires the checked fixture identity, semantic hashes and
blocked decisions to match.

## Rat-splat

`OrbitCamera` and `SplatCameraInput` live in `splat-core::orbit`, so every
backend shares the same clamped camera state and typed intents.

`SplatFrame::render(scene, camera, cell_width, cell_height)` rasterizes
`cell_width × 2 * cell_height` pixels on the update path. `SplatWidget` paints
the stored frame with `▀` cells (foreground top pixel, background bottom
pixel), true colour or xterm-256 fallback. `OrbitCamera::apply` accepts typed
`Orbit`, `Zoom` and `Reset` messages and clamps pitch and distance.
`SplatFrame::present(options)` is the checked image path. The caller supplies
the detected `ImageProtocol` (from `rat_image::detect_protocol` over a
caller-owned snapshot), the terminal cell bounds and a `TerminalImageLimits`
profile. The frame is PNG-encoded once and admitted by
`rat_image::prepare_terminal_image`, so Kitty, iTerm2 and Sixel output obeys
the same encoded/source/decoded/prepared/chunk/palette/work limits as every
other terminal image; `SplatPresentation::Image` carries the prepared bytes
and row count. `ImageProtocol::None`, an encoding failure, or a request the
limits refuse returns `SplatPresentation::HalfBlock` with the half-block style
and a `SplatImageFallback` reason, so terminals without a protocol keep the
default path. `rat-splat/tests/presentation.rs` asserts the Kitty, iTerm2 and
Sixel headers, row counts, prepared-byte lengths and deterministic output, and
proves that both the no-protocol and refused-request fallbacks produce no
protocol bytes. `SplatFrame::encode_png` remains available for callers that
already own a `rat-image` request.

`rat-showcase --splat` mounts the panel interactively: `1`, `2` and `3`
select the Gaussian, soft-triangle and opaque-mesh fixtures, arrows or `hjkl`
orbit, `+`/`-` zoom, `r` resets and `q` quits. Switching fixtures resets the
camera; only a camera or fixture change re-rasterizes, and the draw path
paints the stored frame. `rat-showcase --splat-receipt
docs/generated/splat/terminal-runtime-receipt.txt` draws all three fixtures
through a real PTY in an 80x24 cell grid and records four buffer digests per
fixture: initial, orbit, zoom and reset. For each fixture's final frame it also
prepares the same PNG for Kitty, iTerm2 and Sixel through `rat-image` and
records the blake3 digest of every admitted byte stream
(`fixture_prepared=`), alongside the image path, bounds, protocol roster,
limit profile and fallback rule. Preparation runs in the receipt path, not the
draw path; a refused request fails the run instead of recording an image hash.
The receipt is written through a pending file so a failed run never publishes
stale evidence.
`tools/check-splat-runtime.sh policy` checks the receipt shape, crate
formatting and focused tests; `... runtime` rebuilds the binary, reproduces
the receipt twice under `script`, compares it with the checked file, and
rejects regular-file, missing-path and extra-argument runs.

## Iced-splat

`iced-splat::render_handle` rasterizes through `splat-core` and returns an
`iced::widget::image::Handle`; `render_handle_with_options` accepts the same
SH and LOD options as the core. `SplatView` caches the handle and re-rasterizes
only when typed orbit input or the requested size changes. The handle works
with the pinned tiny-skia renderer, including the `iced-widgets` headless
surface, and covers Gaussian, soft-triangle and opaque-mesh sets, including
rest SH degrees 1–3.

`iced_splat::gpu_path()` returns `Some("wgpu-27")` only when the `gpu` feature
is compiled; otherwise it returns `None`, so a caller cannot claim a GPU render
from a default build. `sh_degree_supported()` returns 3 for the CPU fallback.

### GPU path (`iced-splat/gpu`, wgpu 27)

The opt-in `gpu` feature enables `iced/wgpu` and adds
`iced/crates/iced-splat/src/gpu/`:

- Instanced Gaussian quads whose conic, radius and centre come from
  `Camera::gaussian_footprint` — the same EWA projection the CPU raster uses,
  so the two paths describe one primitive.
- A depth-tested indexed opaque-mesh pipeline (view-space vertices, `Less`
  depth, no sort) and an alpha-blended soft-triangle pipeline using the paper's
  `I = ReLU(phi/phi_s)^sigma` window, evaluated from flat edge-line varyings.
- `SortWorker`: the per-primitive depth sort runs on a dedicated thread; the UI
  thread only submits keys and takes a finished order. `SplatRenderer` rebuilds
  the primitive when the worker result arrives, and the pipeline re-uploads a
  buffer only when its revision changes. The depth texture is recreated when the
  physical viewport changes.
- `SplatProgram` mounts a prepared primitive through `iced::widget::shader`.
  `iced-showcase --features splat-gpu` mounts the `gaussian_cloud` fixture with
  arrow-key orbit, `+`/`-` zoom and `r` reset.

**Measured** (host `aspen3`, AMD Radeon 8060S / RADV STRIX_HALO, Vulkan 1.4.354,
wgpu 27.0.1, `cargo test -p iced-splat --features gpu`, release-independent
debug-profile tests): Gaussian GPU-vs-CPU mean absolute error 0.61/255, opaque
mesh 0.01/255, soft triangles 0.02/255 at 64×64; spherical harmonics degree 0–3
match `Shade_capped` to 0.0 (worst channel) on `shaded_gaussians`; the worker
sort accepts 1,000,000 keys in 6–8 µs of caller time while the worker takes
28–80 ms. Resize and device-loss recovery re-create pipelines without panicking.

**The primary GPU sort is a stable LSD radix sort.** `SortBackend` selects one
of three runtime backends: `GpuRadix` (the default when a device is enabled),
`GpuBitonic` (the previous network, kept as a GPU fallback), and `Cpu`
(`splat_core::radix_sort`, the shipping fallback). The radix path runs four
4-bit digit passes over the 16-bit depth key, not the onesweep/decoupled-lookback
design, but it is stable by construction:

- `histogram` writes 16 per-digit counts for every 1,024-element block.
- `scan` walks blocks in ascending order per digit, turns counts into exclusive
  block offsets, and writes the global digit bases.
- `scatter` gives every thread a contiguous 8-element chunk, counts its own
  per-digit histogram, scans it across the block's 128 threads in thread order,
  and writes `digit base + block offset + thread prefix + intra-chunk rank`.

Because block, thread and chunk order all follow submission order and the
prefix scans are sequential, equal keys keep submission order. The scatter
uses no atomics, so tie order cannot depend on scheduling; this is not the
atomic-add scatter that broke ties on 200+ element fixtures.

`cargo test -p iced-splat --features gpu` covers the parity requirement on the
real RADV device: tie-heavy 200/210-element fixtures, the existing 4,096/10,000
/20,000-key fixtures, Gaussian fixture keys at 1,000,000 splats, a
`index % 37` one-million-key tie fixture, and a 5,000,000-key fixture, all
compared byte-for-byte with `splat_core::radix_sort`; the bitonic backend is
held to the same expected order. `SplatRenderer` exposes the selection through
`enable_gpu_sort`, `set_sort_backend` and `sort_backend`, and `gpu_order_with`
compares any subset of backends on the current camera.

Serial release-profile observations (`--test-threads=1`, one run, per-call
buffer construction and readback included, not a frame budget): 1M keys
15.0 ms radix and 21.8 ms bitonic after warm-up, 5M keys 57.7 ms radix, and
the 1M CPU worker sort 11.8 ms in the same process. The first radix and
bitonic calls in a process are slower (16.3 ms and 209.9 ms at 1M) because
the driver compiles the pipelines on first use. On NixOS the test process
needs a Vulkan loader and ICD (`LD_LIBRARY_PATH=/run/opengl-driver/lib`,
`VK_ICD_FILENAMES=/run/opengl-driver/share/vulkan/icd.d/radeon_icd.x86_64.json`);
without one, `request_adapter` reports no Vulkan or GL adapter. Pin the
system driver path rather than a `/nix/store` loader: a store path can be
garbage-collected between runs, which presents as zero adapters.

`docs/generated/splat/gpu-receipt.txt` is the checked triangle-frame
observation from `iced/crates/iced-splat/examples/gpu_triangle_receipt.rs`
(`cargo run --release -p iced-splat --features gpu --example
gpu_triangle_receipt`). On the same host (`AMD Radeon 8060S Graphics (RADV
STRIX_HALO)`, Vulkan, `radv`, Mesa 26.2.6) it renders the real
`SplatPipeline` offscreen with two warm-ups and nine samples. Each sample is
one complete frame: clear, no-op `prepare`, draw, submit, device poll and
readback. The CPU pack is excluded (the primitive is built once).

| GPU frame | Median | p95 |
| --- | ---: | ---: |
| 2M opaque triangles, 80x48 | 1,266 us | 1,870 us |
| 2M opaque triangles, 400x120 | 1,353 us | 17,539 us |
| 64k soft triangles, 80x48 | 1,439 us | 12,462 us |
| 64k soft triangles, 400x120 | 1,606 us | 2,011 us |

GPU/CPU parity in the same receipt is 0.33/255 for the 2M mesh and 12.65/255
for the dense 64k soft cloud at 80x48; the sparse `soft_triangle_cloud(11,
24)` window fixture is 0.01/255 at 64x64. The dense-cloud difference is 8-bit
GPU alpha accumulation over many overlapping layers, not a window difference;
the window is checked on the sparse fixture. This is an offscreen target, not
a window swapchain; it does not claim a display frame rate, and it is one
local adapter observation. The windowed smoke receipt described for #31
remains the (unchecked) compositor-driven path.

### Decision for #31: Option A on wgpu 27

Keep the `ibaryshnikov/iced@1296490` pin (wgpu 27) and, when the GPU path is
enabled, write our own instanced-quad and triangle WGSL pipelines plus an
instance/index buffer built from `splat-core`'s sort. Do not bump the fork to
wgpu 30 for this feature. The lockfile now carries the wgpu 27 graph, the
opt-in `gpu` feature compiles, and its tests run on the real Radeon 8060S
(RADV) device. The default build still reports `gpu_path() == None`, and the
CPU tiny-skia path remains the required fallback.

**Windowed receipts.** `tools/run-iced-gpu-smoke.sh` mounts the 1M fixture in a
real Iced window and drives the two resizes from outside the client, because a
Wayland client cannot set its own `xdg_toplevel` size. On Wayland the runner
follows the stage trace, moves the window to the floating layout and issues
`set-window-width`/`set-window-height` through niri IPC; on X11 it uses
`xdotool windowsize`. Both checked receipts select RADV STRIX_HALO, pack
1,000,000 Gaussians, accept both orbit and zoom inputs, observe the ordered
700×520 then 900×650 resize transitions, and complete the in-process
fresh-device drill on the same adapter with 1782 covered pixels before and
after. The Wayland receipt (`docs/generated/iced/gpu-smoke-receipt.json`)
measures p50 175,873 µs and p95 260,727 µs over 60 redraw intervals (min
120,998 µs, max 297,717 µs). The X11 receipt
(`docs/generated/iced/gpu-smoke-x11-receipt.json`), recorded against the
session's XWayland display with the xdotool driver, measures p50 82,472 µs and
p95 202,804 µs (min 322 µs, max 433,655 µs). Frame intervals are measured per
run and vary with desktop load, so the receipts are validated host records
rather than reproducible byte artifacts.

## Met-splat

`met-splat` owns one `<canvas>` and offers two stacked surfaces: a WebGL2
canvas and a Canvas 2D fallback. `SplatCanvas` renders `splat-core` scenes
through three WebGL2 pipelines: instanced screen-space quads for Gaussians, a
per-vertex triangle pipeline whose GLSL fragment shader evaluates the paper's
`ReLU(phi / phi_incenter)^sigma` window for soft triangles, and an indexed,
depth-tested triangle pipeline for opaque meshes. Arrow keys orbit, `+`/`-`
zoom, and `r` resets; no auto-orbit runs under reduced motion.

The soft-triangle buffer stores, per vertex, the clip position, the three
normalized edge lines, `phi_incenter`, colour and `(sigma, opacity)`; all three
vertices of a triangle repeat the same flat window parameters. Edge lines are
packed in `gl_FragCoord` pixels (bottom-left origin), so the GLSL distance and
the CPU `SoftTriangleWindow` use one sign convention: negative inside, zero on
an edge, positive outside. `met-splat`'s unit test reconstructs coverage from
the packed lines and compares it with the CPU window over an interior grid.
Mixed Gaussian and soft-triangle sets draw as two blended passes (Gaussians
first), not in scene-set order; the checked canvas fixtures are single-set.

The platform-neutral model projects to normalized device coordinates, packs
the GPU buffer layouts, selects `WebGl2` or `Canvas2d` from capability and
context-loss facts, and produces the CPU fallback frame. It is compiled and
tested on the host. A single Gaussian set at or above `WORKER_SORT_THRESHOLD`
(4,096) takes the GPU projection path: position, scale, colour and opacity
live in three `RGBA32F` texels per Gaussian uploaded once at mount, the
Blob-URL worker owns the packed positions, builds the quantized depth keys,
runs the stable counting sort and returns a `Uint32Array` permutation, and the
vertex shader projects the set from camera uniforms. A new order is one
`R32UI` texture upload from the transferred array, with no wasm-side copy.
The renderer asks for two oracle responses per mount and compares the worker's
keys and order against `gaussian_sort_keys` plus `stable_radix_order`; later
camera changes accept the worker's monotonic self-check. Smaller scenes,
meshes and multi-set scenes keep the CPU projector and the CPU sort stays as
the fallback. Context loss swaps to the 2D canvas, and restore remounts the GL
objects with a bumped context generation.

The WebGL2 instance buffer stores degree-0 RGB and opacity only.
`webgl_sh_degree_supported()` returns 0, and
`project_draw_data_with_order` refuses any scene whose
`SceneCapabilities::max_sh_degree` is higher with
`SplatError::Unsupported { format: "met-splat-webgl2", .. }`. The component
then mounts the Canvas 2D fallback, which evaluates the rest SH through
`splat-core`. This is deliberate: drawing the base colour while claiming the
GPU path rendered the scene would be a silent visual lie.

`docs/generated/splat/browser-runtime-receipt.json` is the checked browser
runtime receipt (Chrome for Testing 149.0.7827.53). It names the unmasked
WebGL adapter, asserts a painted WebGL2 frame for the Gaussian, soft-triangle
and opaque-mesh canvases, keyboard orbit on each, a Canvas 2D repaint for each
after a dispatched context loss, listener cleanup, and the wasm bundle delta.
It also records `mesh_mode=webgl2-indexed-depth-test`,
`soft_mode=glsl-relu-phi-sigma`, and a bounded
`render + readPixels <= 100 ms` completion fact for both triangle canvases on
the software rasterizer. That bound is a readback completion observation, not
a display frame budget and not a hardware-GPU claim. The wasm adapter is also
checked with `cargo check -p met-splat --target wasm32-unknown-unknown`.

The checked browser mesh canvas is the 242-triangle `triangle_mesh(7, 12)`
fixture, not the 2M scene: a 2M-triangle wasm fixture plus SwiftShader cannot
be bounded inside the harness. The 2M opaque frame times are the CPU receipt
and the offscreen RADV receipt; no WebGL 2M frame time is claimed.

The web path opens a WebGL2 context; it does not open a WebGL1-only context.
The opaque indexed draw needs only WebGL1-level features, but a browser without
WebGL2 takes the Canvas 2D whole-canvas fallback, so no WebGL1-only path is
claimed.

The same receipt records the #32 one-frame result on the pinned Chrome for
Testing / SwiftShader harness: 60 of 60 animation-frame gaps at the 60 Hz
cadence, p95 and max 15 ms on the receipt's 5 ms grid, a one-frame (16 ms
upper-bound) bucket for the whole animation-frame callback, the camera-uniform
write, the order texture upload and the sort-response task, no main-thread key
build, and a 100 ms worker key-build-and-sort off the main thread. The same
harness reported p95 200 ms / max 500 ms before the change; instrumentation attributed the failure
to 87 ms of CPU projection-and-pack plus up to 69 ms of main-thread key
building per frame, not to the worker sort or the upload.

The timing facts are measured on an isolated mount:
`?splat_1m=1&splat_only=1m` suppresses the Gaussian, soft-triangle and mesh
canvases, so only the 1M animation-frame loop is on the page. The harness
asserts that those three canvas ids are absent before it starts the probe.
The triangle, orbit, context-loss, listener and painted-frame facts then run
on the default `?splat_1m=1` page, and both phases merge into one receipt body.
The default page's four canvases therefore stay covered without adding their
animation-frame work to the one-frame timing measurement.

## Unavailable backend decisions

These pieces are recorded as unavailable rather than stubbed or faked. The
checked capability receipt is
`docs/generated/splat/backend-capability-receipt.txt`.

| Piece | Decision | Why / unlock condition |
| --- | --- | --- |
| GPU radix sort | Implemented for the opt-in wgpu 27 path: a stable four-pass 4-bit LSD radix sort with block histograms and ordered scans, selectable with the bitonic and CPU backends. Met-splat's WebGL2 path keeps the stable worker counting sort because WebGL2 has no compute shaders. | Order parity is checked against `splat_core::radix_sort` on 200+, 1M and 5M-key fixtures in `iced-splat/tests/gpu.rs`; the remaining work is a GPU-raster frame receipt, not the sort. |
| GPU SH | Implemented for the opt-in wgpu 27 path: `gpu/sh.rs` evaluates degrees 0–3 and matches `shade_capped` to 0.0 worst-channel error on `shaded_gaussians`. The default build still reports `gpu_path() == None`; met-splat's WebGL2 projection refuses higher SH and falls back to Canvas 2D. | Met/WebGL2 would need a GLSL basis and a fragment shader that evaluates rest SH; the CPU Canvas 2D fallback is the honest browser path until then. |
| Chunked spatial partitioning | Not implemented. LOD is per-primitive: opacity, projected size, viewport bounds and the global budget. There is no chunk grid, so a scene still visits every primitive once per selection. | A chunk grid should land with a query-level test (a chunk outside the frustum is skipped without visiting its primitives) and a measured large-scene selection cost, neither of which exists yet. Per-primitive culling stays the honest baseline until then. |
| SOG loader | Not implemented. No SOG bytes are detected, loaded or claimed. | SOG compresses means/SH into WebP textures inside a container; this workspace has no WebP decoder dependency and the offline lockfile cannot add one. Unlock by writing the loader from the published spec with a bounded WebP decoder or a pure-Rust decode path, then a fixture that matches the PLY scene. |
| WebP export | Not implemented and not needed for the shipping handoff. `rat-splat` encodes PNG with the existing workspace `png` dependency. | `rat-image` accepts WebP input, but adding a WebP encoder would grow the dependency graph without a demonstrated need. Revisit only if a protocol needs smaller frames than PNG. |
| Measured 5M LOD budget | Recorded in the CPU benchmark receipt: 5M Gaussian sort median 63,886 us and Desktop `select_lod` median 1,033,556 us with two warm-ups and nine samples. Both LOD frames exceeded the five-second per-sample bound (5.286 s at 80x48, 5.755 s at 400x120) and are recorded as blocked, so no 5M frame is inside an interactive budget. | A 5M GPU-raster frame path is still needed to claim a hardware-accelerated budget; the CPU numbers are measured and over budget rather than missing. |
| GPU measurement | GPU sort order parity and single-run sort timings are measured by `iced-splat/tests/gpu.rs`; `gpu-receipt.txt` records offscreen RADV frame times for the 2M opaque mesh and the 64k soft-triangle cloud, with CPU parity at stated tolerances. The windowed 1M receipts record p50 175,873 µs / p95 260,727 µs on Wayland and p50 82,472 µs / p95 202,804 µs on XWayland, both on RADV STRIX_HALO. No 5M GPU frame-time receipt exists. | The offscreen receipt is not a window swapchain, and no receipt measures a 5M scene. A 5M GPU frame remains unmeasured; MAE parity alone is not a timing claim. |

## Remaining backend work

- #30: the showcase panel and PTY receipt ship, the 1M-Gaussian half-block
  frame time is recorded at 80x24 and 200x60 cells in the CPU benchmark
  receipt, and the Kitty/iTerm2/Sixel path is prepared and checked through
  `rat-image` with prepared-byte hashes in the terminal receipt. The Ratzilla
  half-block proof and a live protocol-writer mount in the interactive panel
  remain.
- #31: the opt-in wgpu 27 shader widget and pipelines ship and are exercised by
  `cargo test -p iced-splat --features gpu` on RADV. Both window paths now have
  checked receipts from `tools/run-iced-gpu-smoke.sh`, and both select RADV
  STRIX_HALO, pack 1,000,000 Gaussians, accept orbit and zoom, observe the
  ordered 700×520 then 900×650 resize transitions, and complete the in-process
  fresh-device drill with 1782 covered pixels before and after. The Wayland
  receipt (`docs/generated/iced/gpu-smoke-receipt.json`) comes from a niri
  session, executes 76 real GPU draws through the shader widget, and measures
  p50 129,699 µs / p95 233,348 µs (min 117,000 µs, max 266,835 µs) over 60
  redraw samples. The X11 receipt
  (`docs/generated/iced/gpu-smoke-x11-receipt.json`) comes from the session's
  XWayland display with the xdotool resize driver, executes 82 draws, and
  measures p50 73,754 µs / p95 152,057 µs (min 265 µs, max 358,582 µs). The
  Wayland compositor drives that resize because a Wayland client cannot size
  its own surface. A sterile Xvfb+lavapipe display remains unusable for this
  proof: llvmpipe draws, but the frame subscription stops after the initial
  camera inputs and the attempt ended at `zoom` with “the zoom stage did not
  complete within 30 seconds” and no observed sizes. The CPU fallback remains
  the default.
- #32: `met-splat` is mounted and the browser receipt records WebGL2, the
  Canvas 2D fallback, worker-order parity, listener cleanup, the wasm
  bundle-size delta, and the one-frame result. On the 1M fixture the GPU
  transform and worker-owned keys hold the whole animation-frame callback and
  the sort-response task inside one 60 Hz frame; 60 of 60 measured frame gaps
  sit at the 60 Hz cadence (p95 and max 15 ms on the receipt's 5 ms grid). The
  timing phase mounts only the 1M canvas (`splat_only=1m`); the triangle and
  context facts run on the default page, merged into the same receipt.
  Desktop and mobile shell mounts of the Canvas 2D fallback remain open.
- #33: the CPU slices and the GPU sort ship: degrees 0–3 SH with a quality cap,
  PLY `f_rest_*` round trips, CPU LOD/culling with target budgets,
  deterministic goldens, and a stable GPU radix sort with CPU/bitonic
  fallbacks and order parity at 200+, 1M and 5M keys. The 5M LOD/culling and
  LOD-frame costs are recorded in the CPU benchmark receipt; a 5M
  GPU-rasterized frame budget remains unmeasured, as recorded above.
- #34: close-ready for the triangle-specific acceptance; the only remaining
  display cells are shared infrastructure tracked elsewhere: a live
  Kitty/iTerm2/Sixel emission (the receipt checks prepared bytes; live
  protocol writing is #30) and a windowed iced swapchain frame (the GPU
  receipt is offscreen; the windowed sample is #31). The loaders,
  byte-stable CPU z-buffer goldens, paper window function with
  incenter/edge/outside tests, centroid-depth sort and alpha blending ship in
  `splat-core`. Opaque meshes and soft triangles display through the real
  rat-splat PTY receipt (half-block plus Kitty/iTerm2/Sixel prepared bytes),
  the iced CPU tiny-skia handle and the wgpu 27 depth/soft pipelines, and the
  met-splat WebGL2 indexed/GLSL-window pipelines plus the Canvas 2D fallback,
  each with a checked receipt. The scene-licence note pins every fixture and
  excludes `LICENSE_GS` code. Frame time is recorded on the reference Linux
  machine for the 2M opaque mesh (CPU median 121,484 us at 80x48 and 135,925 us
  at 400x120; RADV offscreen median 1,266 us and 1,353 us) and for the 64k
  soft-triangle fixture (CPU 35,327 us and 102,182 us; iced GPU 1,439 us and
  1,606 us; browser software readback under the recorded 100 ms completion
  bound). Non-claims are recorded per receipt: the GPU numbers are offscreen,
  not a window swapchain; the web path is WebGL2, not a WebGL1-only context;
  and mixed Gaussian/soft sets use two blended passes rather than scene order.
