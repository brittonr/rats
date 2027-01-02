//! WGSL sources for the opt-in wgpu 27 splat pipelines.
//!
//! The Gaussian fragment evaluates the same conic `splat-core`'s CPU raster
//! uses (`Camera::gaussian_footprint`), so the two paths describe one
//! primitive rather than two approximations. The soft-triangle fragment
//! evaluates the paper's window function `I = ReLU(phi(p) / phi(s))^sigma`
//! with `phi` the maximum of the three negative-inside edge distances. The
//! spherical-harmonics snippet mirrors `math::sh_rest_basis` coefficient for
//! coefficient; `tests/gpu.rs` compares the two on real coefficients.

/// Shared uniforms for both pipelines. 64 bytes.
pub const GLOBALS_WGSL: &str = r#"
struct Globals {
    viewport: vec2<f32>,
    _pad0: vec2<f32>,
    projection: vec4<f32>,
    depth: vec4<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;
"#;

/// Instanced screen-space Gaussian quads.
///
/// Instance stride is 12 `f32`: centre/radius/opacity, conic, colour.
pub const GAUSSIAN_WGSL: &str = r#"
struct Globals {
    viewport: vec2<f32>,
    _pad0: vec2<f32>,
    projection: vec4<f32>,
    depth: vec4<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;

struct Instance {
    @location(0) center_radius: vec4<f32>,
    @location(1) conic: vec4<f32>,
    @location(2) color: vec4<f32>,
};

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) conic: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) opacity: f32,
};

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32, instance: Instance) -> VertexOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(1.0, -1.0),
        vec2<f32>(-1.0, 1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, 1.0),
        vec2<f32>(1.0, -1.0),
    );
    let corner = corners[vertex_index];
    // One pixel of guard so the fragment's pixel-centre test sees the same
    // support the CPU loop's floor/ceil bounds do.
    let extent = instance.center_radius.z + 1.0;
    let local = corner * vec2<f32>(extent, extent);
    let pixel = instance.center_radius.xy + local;
    let ndc = vec2<f32>(
        pixel.x / globals.viewport.x * 2.0 - 1.0,
        1.0 - pixel.y / globals.viewport.y * 2.0,
    );
    var out: VertexOut;
    out.position = vec4<f32>(ndc, 0.0, 1.0);
    out.local = local;
    out.conic = instance.conic.xyz;
    out.color = instance.color.rgb;
    out.opacity = instance.center_radius.w;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let dx = in.local.x;
    let dy = in.local.y;
    let power = -0.5 * (in.conic.x * dx * dx + 2.0 * in.conic.y * dx * dy + in.conic.z * dy * dy);
    if (power < -4.5) {
        discard;
    }
    let alpha = in.opacity * exp(power);
    if (alpha < (1.0 / 255.0)) {
        discard;
    }
    return vec4<f32>(in.color, alpha);
}
"#;

/// Opaque, depth-tested indexed triangle mesh.
///
/// Vertices are uploaded in view space; the shader applies the camera's
/// focal/centre projection and a [0, 1] depth mapping, and wgpu clips.
pub const MESH_WGSL: &str = r#"
struct Globals {
    viewport: vec2<f32>,
    _pad0: vec2<f32>,
    projection: vec4<f32>,
    depth: vec4<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) color: vec4<f32>,
};

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_main(in: VertexIn) -> VertexOut {
    var out: VertexOut;
    let depth = max(in.position.z, globals.depth.z);
    out.position = vec4<f32>(
        globals.projection.x * in.position.x,
        globals.projection.y * in.position.y,
        globals.depth.x * depth + globals.depth.y,
        depth,
    );
    out.color = in.color;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    return in.color;
}
"#;

/// Alpha-blended soft triangles using the paper's window function.
///
/// Each triangle contributes three vertices carrying identical flat edge
/// lines, colour, sigma and opacity. Fragment `position.xy` is the framebuffer
/// pixel centre, which is the pixel space the edge lines are expressed in.
pub const SOFT_TRIANGLE_WGSL: &str = r#"
struct Globals {
    viewport: vec2<f32>,
    _pad0: vec2<f32>,
    projection: vec4<f32>,
    depth: vec4<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;

struct VertexIn {
    @location(0) clip: vec3<f32>,
    @location(1) edge0: vec3<f32>,
    @location(2) edge1: vec3<f32>,
    @location(3) edge2: vec3<f32>,
    @location(4) phi_incenter: f32,
    @location(5) color: vec4<f32>,
    @location(6) sigma_opacity: vec2<f32>,
};

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) edge0: vec3<f32>,
    @location(1) @interpolate(flat) edge1: vec3<f32>,
    @location(2) @interpolate(flat) edge2: vec3<f32>,
    @location(3) @interpolate(flat) phi_incenter: f32,
    @location(4) @interpolate(flat) color: vec4<f32>,
    @location(5) @interpolate(flat) sigma_opacity: vec2<f32>,
};

struct FragmentIn {
    @location(0) @interpolate(flat) edge0: vec3<f32>,
    @location(1) @interpolate(flat) edge1: vec3<f32>,
    @location(2) @interpolate(flat) edge2: vec3<f32>,
    @location(3) @interpolate(flat) phi_incenter: f32,
    @location(4) @interpolate(flat) color: vec4<f32>,
    @location(5) @interpolate(flat) sigma_opacity: vec2<f32>,
};

// Positive-inside distance to the line a*x + b*y + c = 0. The window's phi is
// the negated maximum over the three edges, so it is negative inside.
fn edge_distance(edge: vec3<f32>, point: vec2<f32>) -> f32 {
    return edge.x * point.x + edge.y * point.y + edge.z;
}

@vertex
fn vs_main(in: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.position = vec4<f32>(in.clip, 1.0);
    out.edge0 = in.edge0;
    out.edge1 = in.edge1;
    out.edge2 = in.edge2;
    out.phi_incenter = in.phi_incenter;
    out.color = in.color;
    out.sigma_opacity = in.sigma_opacity;
    return out;
}

@fragment
fn fs_main(in: FragmentIn, @builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let point = position.xy;
    let distance = max(max(edge_distance(in.edge0, point), edge_distance(in.edge1, point)), edge_distance(in.edge2, point));
    // phi is negative inside the triangle, matching the paper's convention.
    let phi = distance;
    if (phi >= 0.0 || in.phi_incenter >= 0.0) {
        discard;
    }
    let coverage = clamp(phi / in.phi_incenter, 0.0, 1.0);
    let intensity = select(pow(coverage, in.sigma_opacity.x), 1.0, in.sigma_opacity.x <= 0.0);
    let alpha = in.color.a * in.sigma_opacity.y * intensity;
    if (alpha < (1.0 / 255.0)) {
        discard;
    }
    return vec4<f32>(in.color.rgb, alpha);
}
"#;

/// Standard real-SH rest basis for degrees 1-3, in 3DGS coefficient order.
///
/// Mirrors `splat_core::math::sh_rest_basis` (a private helper) and the
/// published 3DGS constants. Keep the two in step: `tests/gpu.rs` compares the
/// evaluated colours.
pub const SH_FUNCTION_WGSL: &str = r#"
const SH_C1: f32 = 0.4886025;
const SH_C2: vec4<f32> = vec4<f32>(1.0925484, -1.0925484, 0.31539157, -1.0925484);
const SH_C2_3: f32 = 0.5462742;
const SH_C3: vec4<f32> = vec4<f32>(-0.5900436, 2.8906114, -0.4570458, 0.37317633);
const SH_C3_3: vec4<f32> = vec4<f32>(-0.4570458, 1.4453057, -0.5900436, 0.0);

fn sh_rest_basis(direction_in: vec3<f32>, degree: u32, basis: ptr<function, array<f32, 15>>) {
    let length_squared = dot(direction_in, direction_in);
    if (length_squared <= 1.0e-12) {
        return;
    }
    let direction = direction_in * inverseSqrt(length_squared);
    let x = direction.x;
    let y = direction.y;
    let z = direction.z;
    (*basis)[0] = -SH_C1 * y;
    (*basis)[1] = SH_C1 * z;
    (*basis)[2] = -SH_C1 * x;
    let xx = x * x;
    let yy = y * y;
    let zz = z * z;
    let xy = x * y;
    let yz = y * z;
    let xz = x * z;
    if (degree >= 2u) {
        (*basis)[3] = SH_C2.x * xy;
        (*basis)[4] = SH_C2.y * yz;
        (*basis)[5] = SH_C2.z * (2.0 * zz - xx - yy);
        (*basis)[6] = SH_C2.w * xz;
        (*basis)[7] = SH_C2_3 * (xx - yy);
    }
    if (degree >= 3u) {
        (*basis)[8] = SH_C3.x * y * (3.0 * xx - yy);
        (*basis)[9] = SH_C3.y * xy * z;
        (*basis)[10] = SH_C3.z * y * (4.0 * zz - xx - yy);
        (*basis)[11] = SH_C3.w * z * (2.0 * zz - 3.0 * xx - 3.0 * yy);
        (*basis)[12] = SH_C3_3.x * x * (4.0 * zz - xx - yy);
        (*basis)[13] = SH_C3_3.y * z * (xx - yy);
        (*basis)[14] = SH_C3_3.z * x * (xx - 3.0 * yy);
    }
}
"#;

/// Compute shader evaluating rest SH for one Gaussian per invocation.
///
/// Primitive stride is 51 `f32`: position (3), base colour (3), 45 rest
/// coefficients in basis-major RGB order.
pub const SH_WGSL: &str = r#"
struct ShParams {
    count: u32,
    degree: u32,
    _pad0: u32,
    _pad1: u32,
    view: vec4<f32>,
};

@group(0) @binding(0) var<uniform> params: ShParams;
@group(0) @binding(1) var<storage, read> primitives: array<f32>;
@group(0) @binding(2) var<storage, read_write> colors: array<f32>;

const PRIMITIVE_STRIDE: u32 = 51u;

fn rest_coefficient(primitive_base: u32, coefficient: u32, channel: u32) -> f32 {
    return primitives[primitive_base + 6u + coefficient * 3u + channel];
}

fn evaluate(primitive_base: u32, direction: vec3<f32>) -> vec3<f32> {
    var basis: array<f32, 15>;
    sh_rest_basis(direction, params.degree, &basis);
    var color = vec3<f32>(
        primitives[primitive_base + 3u],
        primitives[primitive_base + 4u],
        primitives[primitive_base + 5u],
    );
    let count = select(0u, 3u, params.degree >= 1u)
        + select(0u, 5u, params.degree >= 2u)
        + select(0u, 7u, params.degree >= 3u);
    for (var coefficient = 0u; coefficient < count; coefficient += 1u) {
        let weight = basis[coefficient];
        color = color + weight * vec3<f32>(
            rest_coefficient(primitive_base, coefficient, 0u),
            rest_coefficient(primitive_base, coefficient, 1u),
            rest_coefficient(primitive_base, coefficient, 2u),
        );
    }
    return color;
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let index = id.x;
    if (index >= params.count) {
        return;
    }
    let primitive_base = index * PRIMITIVE_STRIDE;
    let position = vec3<f32>(
        primitives[primitive_base],
        primitives[primitive_base + 1u],
        primitives[primitive_base + 2u],
    );
    let direction = position - params.view.xyz;
    let color = evaluate(primitive_base, direction);
    colors[index * 4u] = color.x;
    colors[index * 4u + 1u] = color.y;
    colors[index * 4u + 2u] = color.z;
    colors[index * 4u + 3u] = 1.0;
}
"#;

/// Bitonic sort over `(16-bit depth key, 32-bit index)` composites.
///
/// The composite order equals `splat-core`'s stable order including ties. One
/// thread per compare-exchange pair; the host walks the network and pads the
/// element count to a power of two with the maximum element. Keys and indices
/// are compared as a pair so the shader needs no 64-bit integer support, which
/// the pinned Iced device does not request.
pub const SORT_WGSL: &str = r#"
struct SortParams {
    count: u32,
    size: u32,
    stride: u32,
    _pad1: u32,
};

struct Element {
    key: u32,
    index: u32,
};

@group(0) @binding(0) var<uniform> params: SortParams;
@group(0) @binding(1) var<storage, read_write> values: array<Element>;

fn less(left: Element, right: Element) -> bool {
    if (left.key != right.key) {
        return left.key < right.key;
    }
    return left.index < right.index;
}

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let pair = id.x;
    let half = params.stride;
    // Pair p maps to the left index whose bit `half` is clear.
    let left = (pair / half) * half * 2u + (pair % half);
    let right = left + half;
    if (right >= params.count) {
        return;
    }
    let a = values[left];
    let b = values[right];
    let ascending = (left & params.size) == 0u;
    let should_swap = ascending == less(b, a);
    if (should_swap) {
        values[left] = b;
        values[right] = a;
    }
}
"#;

/// Stable LSD radix sort over `(16-bit key, 32-bit index)` pairs.
///
/// Three entry points implement one stable 4-bit digit pass:
///
/// - `histogram` counts every digit per 1024-element block into
///   `block_hist[block * 16 + digit]`.
/// - `scan` turns those counts into exclusive per-block offsets and writes the
///   global digit bases. It runs one workgroup of 16 threads (one per digit)
///   and walks blocks in ascending order, so block order is preserved.
/// - `scatter` rebuilds each thread's own 16-bin histogram, converts it to an
///   exclusive prefix over the 128 threads of the block, and writes every
///   element to `digit_base + block_offset + thread_offset + intra_chunk_rank`.
///   Threads cover contiguous 8-element chunks, so the destination rank is the
///   original element order restricted to equal digits: the pass is stable.
///
/// Four passes (shifts 0, 4, 8 and 12) reproduce `splat_core::radix_sort`
/// exactly, including submission order for equal keys. Buffers hold elements
/// as two consecutive `u32` values (key, index) and are padded to whole blocks.
pub const RADIX_WGSL: &str = r#"
struct RadixParams {
    count: u32,
    blocks: u32,
    shift: u32,
    _pad: u32,
};

@group(0) @binding(0) var<uniform> params: RadixParams;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<storage, read_write> dst: array<u32>;
@group(0) @binding(3) var<storage, read_write> block_hist: array<u32>;
@group(0) @binding(4) var<storage, read_write> digit_bases: array<u32>;

const THREADS: u32 = 128u;
const CHUNK: u32 = 8u;
const BINS: u32 = 16u;
const BLOCK: u32 = 1024u;

var<workgroup> local_hist: array<u32, 2048>;
var<workgroup> digit_totals: array<u32, 16>;

@compute @workgroup_size(128)
fn histogram(
    @builtin(workgroup_id) wid: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
) {
    let thread = lid.x;
    for (var bin = 0u; bin < BINS; bin = bin + 1u) {
        local_hist[thread * BINS + bin] = 0u;
    }
    workgroupBarrier();
    let start = wid.x * BLOCK + thread * CHUNK;
    for (var offset = 0u; offset < CHUNK; offset = offset + 1u) {
        let position = start + offset;
        if (position < params.count) {
            let key = src[position * 2u];
            let digit = (key >> params.shift) & 15u;
            local_hist[thread * BINS + digit] = local_hist[thread * BINS + digit] + 1u;
        }
    }
    workgroupBarrier();
    if (thread < BINS) {
        var total = 0u;
        for (var source = 0u; source < THREADS; source = source + 1u) {
            total = total + local_hist[source * BINS + thread];
        }
        block_hist[wid.x * BINS + thread] = total;
    }
}

@compute @workgroup_size(16)
fn scan(@builtin(local_invocation_id) lid: vec3<u32>) {
    let digit = lid.x;
    var running = 0u;
    for (var block = 0u; block < params.blocks; block = block + 1u) {
        let slot = block * BINS + digit;
        let count = block_hist[slot];
        block_hist[slot] = running;
        running = running + count;
    }
    digit_totals[digit] = running;
    workgroupBarrier();
    if (digit == 0u) {
        var base = 0u;
        for (var bin = 0u; bin < BINS; bin = bin + 1u) {
            let count = digit_totals[bin];
            digit_totals[bin] = base;
            base = base + count;
        }
    }
    workgroupBarrier();
    digit_bases[digit] = digit_totals[digit];
}

@compute @workgroup_size(128)
fn scatter(
    @builtin(workgroup_id) wid: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
) {
    let thread = lid.x;
    for (var bin = 0u; bin < BINS; bin = bin + 1u) {
        local_hist[thread * BINS + bin] = 0u;
    }
    workgroupBarrier();
    let start = wid.x * BLOCK + thread * CHUNK;
    for (var offset = 0u; offset < CHUNK; offset = offset + 1u) {
        let position = start + offset;
        if (position < params.count) {
            let key = src[position * 2u];
            let digit = (key >> params.shift) & 15u;
            local_hist[thread * BINS + digit] = local_hist[thread * BINS + digit] + 1u;
        }
    }
    workgroupBarrier();
    if (thread < BINS) {
        var running = 0u;
        for (var source = 0u; source < THREADS; source = source + 1u) {
            let slot = source * BINS + thread;
            let count = local_hist[slot];
            local_hist[slot] = running;
            running = running + count;
        }
    }
    workgroupBarrier();
    for (var offset = 0u; offset < CHUNK; offset = offset + 1u) {
        let position = start + offset;
        if (position < params.count) {
            let key = src[position * 2u];
            let index = src[position * 2u + 1u];
            let digit = (key >> params.shift) & 15u;
            var rank = 0u;
            for (var earlier = 0u; earlier < offset; earlier = earlier + 1u) {
                let other = src[(start + earlier) * 2u];
                if (((other >> params.shift) & 15u) == digit) {
                    rank = rank + 1u;
                }
            }
            let destination =
                digit_bases[digit]
                + block_hist[wid.x * BINS + digit]
                + local_hist[thread * BINS + digit]
                + rank;
            dst[destination * 2u] = key;
            dst[destination * 2u + 1u] = index;
        }
    }
}
"#;
