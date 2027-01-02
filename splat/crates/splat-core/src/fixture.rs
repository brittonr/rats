//! Deterministic seeded fixture scenes and format round trips.
//!
//! These functions are pure: the same `(seed, parameters)` always produces
//! the same scene bytes, with no clock, ambient RNG, environment or file I/O.
//! Large clouds are generated at test time instead of checked in.

use crate::error::SplatError;
use crate::math::normalize_quaternion;
use crate::primitive::{
    Gaussian, GaussianCloud, MeshVertex, PrimitiveSet, SH_REST_COEFFICIENTS, ShCoefficients,
    SoftTriangle, SplatScene, TriangleMesh,
};

pub use crate::export::{export_off, export_ply, export_splat, export_spz};

/// A splitmix64 generator; tiny, deterministic, and dependency free.
#[derive(Clone, Debug)]
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / 16_777_216.0
    }

    fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }

    fn sign(&mut self) -> f32 {
        if self.next_u64() & 1 == 0 { -1.0 } else { 1.0 }
    }

    fn quaternion(&mut self) -> [f32; 4] {
        for _ in 0..16 {
            let candidate = [
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            ];
            let length_squared = candidate.iter().map(|value| value * value).sum::<f32>();
            if length_squared > 1.0e-4 {
                return normalize_quaternion(candidate);
            }
        }
        [0.0, 0.0, 0.0, 1.0]
    }

    fn colour(&mut self) -> [f32; 3] {
        const PALETTE: [[f32; 3]; 6] = [
            [0.95, 0.32, 0.45],
            [0.32, 0.78, 0.62],
            [0.35, 0.55, 0.98],
            [0.98, 0.82, 0.34],
            [0.72, 0.46, 0.95],
            [0.98, 0.55, 0.28],
        ];
        const PALETTE_LEN: u64 = 6;
        let index = match self.next_u64().checked_rem(PALETTE_LEN) {
            Some(0) => 0,
            Some(1) => 1,
            Some(2) => 2,
            Some(3) => 3,
            Some(4) => 4,
            _ => 5,
        };
        debug_assert!(index < PALETTE.len());
        let jitter = self.range(-0.06, 0.06);
        let base = PALETTE[index];
        debug_assert!(jitter.is_finite());
        [
            (base[0] + jitter).clamp(0.0, 1.0),
            (base[1] + jitter).clamp(0.0, 1.0),
            (base[2] + jitter).clamp(0.0, 1.0),
        ]
    }
}

/// Four hand-checkable Gaussians arranged around the origin.
#[must_use]
pub fn tiny_gaussians() -> SplatScene {
    let gaussians = vec![
        Gaussian {
            position: [0.0, 0.0, 0.0],
            scale: [0.35, 0.35, 0.35],
            rotation: [0.0, 0.0, 0.0, 1.0],
            opacity: 1.0,
            color: [0.92, 0.22, 0.31],
            higher_sh: None,
        },
        Gaussian {
            position: [-0.8, 0.45, 0.1],
            scale: [0.24, 0.24, 0.24],
            rotation: [0.0, 0.0, 0.0, 1.0],
            opacity: 0.9,
            color: [0.25, 0.8, 0.45],
            higher_sh: None,
        },
        Gaussian {
            position: [0.75, -0.4, 0.2],
            scale: [0.28, 0.18, 0.22],
            rotation: [0.0, 0.0, 0.382_683_43, 0.923_879_5],
            opacity: 0.85,
            color: [0.28, 0.5, 0.96],
            higher_sh: None,
        },
        Gaussian {
            position: [0.0, 0.7, -0.25],
            scale: [0.16, 0.16, 0.16],
            rotation: [0.0, 0.0, 0.0, 1.0],
            opacity: 0.95,
            color: [1.0, 0.95, 0.9],
            higher_sh: None,
        },
    ];
    debug_assert_eq!(gaussians.len(), 4);
    let scene =
        SplatScene::new().with_set(PrimitiveSet::Gaussians(GaussianCloud::from_vec(gaussians)));
    debug_assert_eq!(scene.primitive_count(), 4);
    scene
}

/// Three Gaussians carrying degree 1, 2 and 3 rest SH coefficients.
///
/// The base degree-0 colour is mid-grey so the additive rest term is visible
/// in a golden image. Coefficients are fixed literals, not seeded, so a golden
/// drift points at the SH basis or the raster compositing rather than the RNG.
#[must_use]
pub fn shaded_gaussians() -> SplatScene {
    const CHANNELS: [[f32; SH_REST_COEFFICIENTS]; 3] = [
        [
            0.18, -0.12, 0.09, 0.06, -0.05, 0.04, -0.03, 0.02, 0.05, -0.04, 0.03, -0.02, 0.01,
            -0.01, 0.02,
        ],
        [
            -0.10, 0.14, -0.08, 0.04, 0.03, -0.06, 0.02, -0.01, -0.03, 0.02, -0.02, 0.03, -0.01,
            0.02, -0.02,
        ],
        [
            0.08, -0.09, 0.12, -0.05, 0.04, 0.03, -0.02, 0.05, 0.02, -0.03, 0.04, -0.01, 0.02,
            -0.02, 0.01,
        ],
    ];
    let deg1 = ShCoefficients::from_channel_major(1, CHANNELS);
    let deg2 = ShCoefficients::from_channel_major(2, CHANNELS);
    let deg3 = ShCoefficients::from_channel_major(3, CHANNELS);
    debug_assert!(deg1.is_some() && deg2.is_some() && deg3.is_some());
    let gaussians = vec![
        Gaussian {
            position: [-0.85, 0.15, 0.0],
            scale: [0.42, 0.34, 0.3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            opacity: 0.95,
            color: [0.5, 0.46, 0.42],
            higher_sh: deg1,
        },
        Gaussian {
            position: [0.85, 0.1, -0.1],
            scale: [0.36, 0.42, 0.3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            opacity: 0.95,
            color: [0.44, 0.5, 0.46],
            higher_sh: deg2,
        },
        Gaussian {
            position: [0.0, 0.8, 0.05],
            scale: [0.34, 0.34, 0.34],
            rotation: [0.0, 0.0, 0.0, 1.0],
            opacity: 0.95,
            color: [0.46, 0.44, 0.52],
            higher_sh: deg3,
        },
    ];
    debug_assert_eq!(gaussians.len(), 3);
    SplatScene::new().with_set(PrimitiveSet::Gaussians(GaussianCloud::from_vec(gaussians)))
}

/// Two soft triangles forming a coloured square.
#[must_use]
pub fn tiny_triangles() -> SplatScene {
    let triangles = vec![
        SoftTriangle {
            vertices: [[-0.6, -0.6, 0.0], [0.6, -0.6, 0.0], [0.6, 0.6, 0.0]],
            sigma: 2.0,
            opacity: 0.9,
            color: [0.95, 0.4, 0.35],
            higher_sh: None,
        },
        SoftTriangle {
            vertices: [[-0.6, -0.6, 0.0], [0.6, 0.6, 0.0], [-0.6, 0.6, 0.0]],
            sigma: 2.0,
            opacity: 0.9,
            color: [0.3, 0.55, 0.95],
            higher_sh: None,
        },
    ];
    SplatScene::new().with_set(PrimitiveSet::SoftTriangles(triangles))
}

/// A stylised pixel-art panel built from an 8x8 grid of Gaussians.
#[must_use]
pub fn pixel_art_grid(seed: u64) -> SplatScene {
    const ROWS: [&str; 8] = [
        ".#....#.", "########", "##o##o##", "########", ".######.", "..####..", "...##...",
        "........",
    ];
    let mut rng = SplitMix64::new(seed);
    let mut gaussians = GaussianCloud::with_capacity(64);
    debug_assert_eq!(ROWS.len(), 8);
    for (row, line) in ROWS.iter().enumerate() {
        for (column, glyph) in line.chars().enumerate() {
            let base = match glyph {
                '#' => [0.94, 0.32, 0.52],
                'o' => [1.0, 0.9, 0.94],
                _ => [0.06, 0.07, 0.12],
            };
            let jitter = rng.range(-0.02, 0.02);
            let position = [
                (column as f32 - 3.5) * 0.5,
                (3.5 - row as f32) * 0.5,
                rng.range(-0.01, 0.01),
            ];
            gaussians.push(Gaussian {
                position,
                scale: [0.24, 0.24, 0.24],
                rotation: [0.0, 0.0, 0.0, 1.0],
                opacity: 1.0,
                color: [
                    (base[0] + jitter).clamp(0.0, 1.0),
                    (base[1] + jitter).clamp(0.0, 1.0),
                    (base[2] + jitter).clamp(0.0, 1.0),
                ],
                higher_sh: None,
            });
        }
    }
    debug_assert_eq!(gaussians.len(), 64);
    SplatScene::new().with_set(PrimitiveSet::Gaussians(gaussians))
}

/// A scalable seeded Gaussian cloud.
#[must_use]
pub fn gaussian_cloud(seed: u64, count: usize) -> SplatScene {
    let mut rng = SplitMix64::new(seed);
    let mut gaussians = GaussianCloud::with_capacity(count);
    debug_assert!(gaussians.is_empty());
    for _ in 0..count {
        let size = rng.range(0.02, 0.15);
        gaussians.push(Gaussian {
            position: [
                rng.range(-2.0, 2.0),
                rng.range(-1.5, 1.5),
                rng.range(-1.0, 1.0),
            ],
            scale: [
                size * rng.range(0.6, 1.4),
                size * rng.range(0.6, 1.4),
                size * rng.range(0.6, 1.4),
            ],
            rotation: rng.quaternion(),
            opacity: rng.range(0.35, 0.95),
            color: rng.colour(),
            higher_sh: None,
        });
    }
    debug_assert_eq!(gaussians.len(), count);
    SplatScene::new().with_set(PrimitiveSet::Gaussians(gaussians))
}

/// A scalable seeded soft-triangle cloud.
#[must_use]
pub fn soft_triangle_cloud(seed: u64, count: usize) -> SplatScene {
    let mut rng = SplitMix64::new(seed);
    let mut triangles = Vec::with_capacity(count);
    debug_assert!(triangles.capacity() >= count);
    for _ in 0..count {
        let centre = [
            rng.range(-2.0, 2.0),
            rng.range(-1.5, 1.5),
            rng.range(-1.0, 1.0),
        ];
        let radius = rng.range(0.1, 0.5);
        let angle = rng.range(0.0, core::f32::consts::TAU);
        let mut vertices = [[0.0_f32; 3]; 3];
        for (index, vertex) in vertices.iter_mut().enumerate() {
            let corner = angle + index as f32 * core::f32::consts::TAU / 3.0;
            *vertex = [
                centre[0] + radius * corner.cos(),
                centre[1] + radius * corner.sin(),
                centre[2] + rng.range(-0.04, 0.04),
            ];
        }
        triangles.push(SoftTriangle {
            vertices,
            sigma: rng.range(1.0, 4.0),
            opacity: rng.range(0.4, 0.95),
            color: rng.colour(),
            higher_sh: None,
        });
    }
    debug_assert_eq!(triangles.len(), count);
    SplatScene::new().with_set(PrimitiveSet::SoftTriangles(triangles))
}

/// Largest accepted grid for [`triangle_mesh`].
///
/// A `1024 x 1024` vertex grid produces 2,093,058 triangles, which keeps the
/// deterministic fixture bounded while covering the roughly 2M-triangle
/// benchmark scene.
pub const TRIANGLE_MESH_MAX_GRID: u32 = 1024;

/// A seeded `grid x grid` vertex coloured mesh with a shallow wave.
///
/// `grid` is clamped to `2..=TRIANGLE_MESH_MAX_GRID` so accidental huge
/// fixtures stay bounded.
#[must_use]
pub fn triangle_mesh(seed: u64, grid: u32) -> SplatScene {
    let grid = grid.clamp(2, TRIANGLE_MESH_MAX_GRID);
    let cells = grid.saturating_sub(1);
    debug_assert!((2..=TRIANGLE_MESH_MAX_GRID).contains(&grid));
    let mut rng = SplitMix64::new(seed);
    let [grid_lo, grid_hi, _, _] = grid.to_le_bytes();
    let grid_usize = usize::from(u16::from_le_bytes([grid_lo, grid_hi]));
    let cells_usize = grid_usize.saturating_sub(1);
    let vertex_count = grid_usize.saturating_mul(grid_usize);
    let mut vertices = Vec::with_capacity(vertex_count);
    for row in 0..grid {
        for column in 0..grid {
            let x = column as f32 / cells as f32 * 2.0 - 1.0;
            let y = row as f32 / cells as f32 * 2.0 - 1.0;
            let z = 0.12 * (x * 2.4 + seed as f32 * 0.01).sin() * (y * 1.8).cos();
            let rgb = rng.colour();
            let color = [rgb[0], rgb[1], rgb[2], 1.0];
            vertices.push(MeshVertex {
                position: [x, y, z],
                color,
            });
        }
    }
    let face_count = cells_usize.saturating_mul(cells_usize).saturating_mul(2);
    let mut faces = Vec::with_capacity(face_count);
    for row in 0..cells {
        for column in 0..cells {
            let top_left = row.saturating_mul(grid).saturating_add(column);
            let top_right = top_left.saturating_add(1);
            let bottom_left = top_left.saturating_add(grid);
            let bottom_right = bottom_left.saturating_add(1);
            faces.push([top_left, bottom_left, top_right]);
            faces.push([top_right, bottom_left, bottom_right]);
        }
    }
    debug_assert_eq!(faces.len(), face_count);
    SplatScene::new().with_set(PrimitiveSet::Mesh(TriangleMesh {
        vertices,
        faces,
        face_colors: Vec::new(),
    }))
}

/// Loads exported bytes back into a scene.
pub fn round_trip(
    scene: &SplatScene,
    format: crate::format::SplatFormat,
) -> Result<SplatScene, SplatError> {
    let bytes = crate::export::export(scene, format)?;
    crate::format::load_scene(&bytes, format, &crate::format::LoadLimits::default())
}

/// Rotation quaternion used by the seeded triangle fixtures.
#[must_use]
pub fn seeded_rotation(seed: u64) -> [f32; 4] {
    SplitMix64::new(seed).quaternion()
}

/// Random-but-deterministic linear colour for a seed.
#[must_use]
pub fn seeded_colour(seed: u64) -> [f32; 3] {
    SplitMix64::new(seed).colour()
}

/// Random sign for a seed, used by fixture geometry helpers.
#[must_use]
pub fn seeded_sign(seed: u64) -> f32 {
    SplitMix64::new(seed).sign()
}
