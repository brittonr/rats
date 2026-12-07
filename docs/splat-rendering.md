# Splat rendering

Renderer-neutral splat support for Gaussian scenes and triangle meshes. The
shared crate is `splat/crates/splat-core`; `subwayrat/crates/rat-splat` is the
Ratatui view. Iced (`iced-splat`), Dioxus (`met-splat`) and the GPU work remain
open on the tracking issues (#30–#34).

## Layout

| Crate | Role | Status |
| --- | --- | --- |
| `splat-core` | Scene types, loaders, exporters, per-primitive sort, CPU rasterizers | implemented, preview |
| `rat-splat` | Half-block Ratatui view, typed orbit camera, PNG handoff for `rat-image` | implemented, preview |
| `iced-splat` | Iced image view over the CPU raster; tiny-skia and headless goldens | implemented, preview |
| `met-splat` | Dioxus canvas: WebGL2 instanced quads, worker sort, Canvas 2D fallback | implemented, preview |

`splat-core` has no renderer, runtime, clock, environment or filesystem
coupling. Every loader takes bytes; renderers take a scene, camera, viewport and
options. It builds for `wasm32-unknown-unknown` with no platform dependencies
beyond `flate2`'s pure-Rust backend.

## Scene model

`SplatScene` holds one or more `PrimitiveSet` values:

- `Gaussians(Vec<Gaussian>)` — position, linear scale, normalized `(x, y, z, w)`
  quaternion, opacity in `[0, 1]`, display-referred linear RGB.
- `SoftTriangles(Vec<SoftTriangle>)` — three world vertices, window exponent
  `sigma`, opacity and colour.
- `Mesh(TriangleMesh)` — indexed vertices with RGBA colours, optional per-face
  colours, drawn through a depth buffer.

`SceneCapabilities` reports `needs_sort`, `needs_blending`, `has_opaque_mesh`
and `max_sh_degree`; backend signatures take the scene and never match on every
primitive variant themselves.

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

## CPU rasterizers

`render_scene(scene, camera, viewport, options)` produces `RgbaImage`.

- Blended path: front-to-back alpha compositing. Gaussians use an EWA
  projection of `R diag(scale²) Rᵀ` with the perspective Jacobian and a 0.3
  low-pass term; soft triangles use `max(0, φ(p) / φ(incenter))^σ` with φ the
  negative minimum-distance-to-edge field.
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
`tiny_triangles`, `pixel_art_grid`, scalable `gaussian_cloud` and
`soft_triangle_cloud`, and `triangle_mesh`. No large captures are checked in.
Exporters round-trip the same scenes through PLY, SPLAT, SPZ and OFF/COFF.

Golden PNGs and half-block buffer snapshots are checked in under
`tests/goldens/` and refreshed explicitly:

```sh
SPLAT_BLESS=1 cargo test -p splat-core --test golden --offline
SPLAT_BLESS=1 cargo test -p rat-splat --offline
cargo test -p splat-core -p rat-splat --offline
```

## Rat-splat

`OrbitCamera` and `SplatCameraInput` live in `splat-core::orbit`, so every
backend shares the same clamped camera state and typed intents.

`SplatFrame::render(scene, camera, cell_width, cell_height)` rasterizes
`cell_width × 2 * cell_height` pixels on the update path. `SplatWidget` paints
the stored frame with `▀` cells (foreground top pixel, background bottom
pixel), true colour or xterm-256 fallback. `OrbitCamera::apply` accepts typed
`Orbit`, `Zoom` and `Reset` messages and clamps pitch and distance.
`SplatFrame::encode_png` produces the encoded image that the existing
`rat-image` boundary already admits for Kitty, iTerm2 and Sixel; terminals
without a protocol keep the half-block path.

`rat-showcase --splat` mounts the panel interactively: `1`, `2` and `3`
select the Gaussian, soft-triangle and opaque-mesh fixtures, arrows or `hjkl`
orbit, `+`/`-` zoom, `r` resets and `q` quits. Switching fixtures resets the
camera; only a camera or fixture change re-rasterizes, and the draw path
paints the stored frame. `rat-showcase --splat-receipt
docs/generated/splat/terminal-runtime-receipt.txt` draws all three fixtures
through a real PTY in an 80x24 cell grid and records four buffer digests per
fixture: initial, orbit, zoom and reset. The receipt is written through a
pending file so a failed run never publishes stale evidence.
`tools/check-splat-runtime.sh policy` checks the receipt shape, crate
formatting and focused tests; `... runtime` rebuilds the binary, reproduces
the receipt twice under `script`, compares it with the checked file, and
rejects regular-file, missing-path and extra-argument runs.

## Iced-splat

`iced-splat::render_handle` rasterizes through `splat-core` and returns an
`iced::widget::image::Handle`; `SplatView` caches the handle and re-rasterizes
only when typed orbit input or the requested size changes. The handle works
with the pinned tiny-skia renderer, including the `iced-widgets` headless
surface, and covers Gaussian, soft-triangle and opaque-mesh sets.

### Decision for #31: Option A on wgpu 27

Keep the `ibaryshnikov/iced@1296490` pin (wgpu 27) and, when the GPU path is
enabled, write our own instanced-quad and triangle WGSL pipelines plus an
instance/index buffer built from `splat-core`'s sort. Do not bump the fork to
wgpu 30 for this feature. The offline lockfile carries no wgpu graph, so the
opt-in shader widget is not compiled here; the CPU fallback above is the
shipping path and the required tiny-skia fallback. Revisit only when the fork
is rebased for other reasons.

## Met-splat

`met-splat` owns one `<canvas>` and offers two stacked surfaces: a WebGL2
canvas and a Canvas 2D fallback. `SplatCanvas` renders `splat-core` scenes
through instanced screen-space quads (Gaussians and soft triangles) and an
indexed, depth-tested triangle pipeline for opaque meshes. Arrow keys orbit,
`+`/`-` zoom, and `r` resets; no auto-orbit runs under reduced motion.

The platform-neutral model projects to normalized device coordinates, packs
the GPU buffer layouts, selects `WebGl2` or `Canvas2d` from capability and
context-loss facts, and produces the CPU fallback frame. It is compiled and
tested on the host. Above `WORKER_SORT_THRESHOLD` (4,096) Gaussians the adapter
posts quantized depth keys to a Blob-URL worker that returns a stable radix
index order; the Rust model reproduces that order exactly and the CPU sort
stays as the fallback. Context loss swaps to the 2D canvas, and restore
remounts the GL objects with a bumped context generation.

The wasm adapter is checked with `cargo check -p met-splat --target
wasm32-unknown-unknown`. A browser runtime receipt, met-showcase mount and
wasm bundle-size measurement remain open on #32; no WebGL2 runtime was
available to this worker.

## Remaining backend work

- #30: the showcase panel and PTY receipt ship. Ratzilla half-block proof and
  live 1M-splat frame-time measurements remain; no timing claim is recorded
  here.
- #31: add the opt-in wgpu 27 shader widget. The CPU fallback and the decision
  ship; the offline lockfile has no wgpu graph, so the GPU path is not compiled
  here.
- #32: mount `met-splat` in met-showcase and record the browser runtime
  receipt and wasm bundle-size growth. The renderer, worker sort, fallback and
  host tests are in place.
- #33: GPU radix sort, SH degrees 1–3, SOG, LOD and culling.
- #34: soft-triangle GPU pipelines and per-backend opaque-mesh slices; the
  shared CPU triangle primitives and rasterizers are in place.
