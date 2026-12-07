//! Scene primitives shared by every splat backend.
//!
//! A [`SplatScene`] holds one or more typed [`PrimitiveSet`] values. Backend
//! code matches on the set kind once and then uses the same sort and raster
//! entry points for every scene; adding a new primitive variant changes the
//! enum, not the backend-facing function signatures.

/// Primitive families understood by the shared sort and raster code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PrimitiveKind {
    /// An anisotropic 3D Gaussian, alpha-blended front to back.
    Gaussian,
    /// A triangle with the Triangle Splatting window function, alpha-blended.
    SoftTriangle,
    /// An opaque indexed triangle mesh drawn through a depth buffer.
    OpaqueMesh,
}

impl PrimitiveKind {
    /// Whether primitives of this kind must be depth sorted before blending.
    #[must_use]
    pub const fn needs_sort(self) -> bool {
        matches!(self, Self::Gaussian | Self::SoftTriangle)
    }

    /// Whether primitives of this kind are alpha blended.
    #[must_use]
    pub const fn needs_blending(self) -> bool {
        matches!(self, Self::Gaussian | Self::SoftTriangle)
    }
}

/// An anisotropic Gaussian splat.
///
/// `scale` is a linear world-space standard deviation per axis (already
/// exponentiated from a loader's log-scale representation). `rotation` is a
/// normalized `[x, y, z, w]` quaternion. `color` is display-referred linear
/// RGB in `[0, 1]`; loaders convert an SH degree-0 coefficient with
/// `0.5 + SH_C0 * dc`. `opacity` is the final alpha in `[0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gaussian {
    pub position: [f32; 3],
    pub scale: [f32; 3],
    pub rotation: [f32; 4],
    pub opacity: f32,
    pub color: [f32; 3],
}

/// A soft triangle splat.
///
/// `vertices` are world-space triangle corners in counter-clockwise order as
/// seen from the front, `sigma` is the window-function exponent, and the
/// remaining fields match [`Gaussian`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoftTriangle {
    pub vertices: [[f32; 3]; 3],
    pub sigma: f32,
    pub opacity: f32,
    pub color: [f32; 3],
}

/// One mesh vertex with straight-alpha RGBA colour in `[0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshVertex {
    pub position: [f32; 3],
    pub color: [f32; 4],
}

/// An indexed opaque triangle mesh.
///
/// `face_colors`, when non-empty, has one RGBA entry per face and overrides
/// per-vertex interpolation. Faces must reference vertices in range; loaders
/// validate this, and the rasterizer additionally ignores out-of-range faces
/// rather than panicking.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TriangleMesh {
    pub vertices: Vec<MeshVertex>,
    pub faces: Vec<[u32; 3]>,
    pub face_colors: Vec<[f32; 4]>,
}

/// A homogeneous set of primitives of one kind.
#[derive(Clone, Debug, PartialEq)]
pub enum PrimitiveSet {
    Gaussians(Vec<Gaussian>),
    SoftTriangles(Vec<SoftTriangle>),
    Mesh(TriangleMesh),
}

impl PrimitiveSet {
    /// The primitive family stored in this set.
    #[must_use]
    pub const fn kind(&self) -> PrimitiveKind {
        match self {
            Self::Gaussians(_) => PrimitiveKind::Gaussian,
            Self::SoftTriangles(_) => PrimitiveKind::SoftTriangle,
            Self::Mesh(_) => PrimitiveKind::OpaqueMesh,
        }
    }

    /// Number of drawable primitives (Gaussians, triangles, or faces).
    #[must_use]
    pub fn len(&self) -> usize {
        match self {
            Self::Gaussians(items) => items.len(),
            Self::SoftTriangles(items) => items.len(),
            Self::Mesh(mesh) => mesh.faces.len(),
        }
    }

    /// Whether the set contains no drawable primitives.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Aggregate capability flags for a scene.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SceneCapabilities {
    /// At least one set needs a depth sort.
    pub needs_sort: bool,
    /// At least one set is alpha blended.
    pub needs_blending: bool,
    /// Highest spherical-harmonics degree present (0 for the current loaders).
    pub max_sh_degree: u8,
    /// Whether an opaque mesh set is present.
    pub has_opaque_mesh: bool,
}

/// A renderer-neutral splat scene.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SplatScene {
    sets: Vec<PrimitiveSet>,
}

impl SplatScene {
    /// Creates an empty scene.
    #[must_use]
    pub fn new() -> Self {
        Self { sets: Vec::new() }
    }

    /// Appends a primitive set and returns the scene.
    #[must_use]
    pub fn with_set(mut self, set: PrimitiveSet) -> Self {
        self.sets.push(set);
        self
    }

    /// Appends a primitive set.
    pub fn push(&mut self, set: PrimitiveSet) {
        self.sets.push(set);
    }

    /// The scene's primitive sets in submission order.
    #[must_use]
    pub fn sets(&self) -> &[PrimitiveSet] {
        &self.sets
    }

    /// Mutable access to the sets, for fixture construction that assigns
    /// per-face colours or replaces a generated set.
    pub fn sets_mut(&mut self) -> &mut [PrimitiveSet] {
        &mut self.sets
    }

    /// Whether the scene contains no primitive sets.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.sets.is_empty()
    }

    /// Total number of drawable primitives across every set.
    #[must_use]
    pub fn primitive_count(&self) -> usize {
        self.sets.iter().map(PrimitiveSet::len).sum()
    }

    /// Aggregate capability flags.
    #[must_use]
    pub fn capabilities(&self) -> SceneCapabilities {
        let mut capabilities = SceneCapabilities::default();
        for set in &self.sets {
            capabilities.needs_sort |= set.kind().needs_sort();
            capabilities.needs_blending |= set.kind().needs_blending();
            capabilities.has_opaque_mesh |= matches!(set, PrimitiveSet::Mesh(_));
        }
        capabilities
    }
}

impl From<PrimitiveSet> for SplatScene {
    fn from(set: PrimitiveSet) -> Self {
        Self::new().with_set(set)
    }
}
