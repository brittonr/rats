//! Scene primitives shared by every splat backend.
//!
//! A [`SplatScene`] holds one or more typed [`PrimitiveSet`] values. Backend
//! code matches on the set kind once and then uses the same sort and raster
//! entry points for every scene; adding a new primitive variant changes the
//! enum, not the backend-facing function signatures.

/// Rest spherical-harmonics coefficients per colour channel for degree 3.
///
/// Degrees 1, 2 and 3 use the first 3, 8 and 15 entries respectively.
pub const SH_REST_COEFFICIENTS: usize = 15;

/// Highest spherical-harmonics degree the CPU path evaluates.
pub const SH_MAX_DEGREE: u8 = 3;

/// Higher-order spherical-harmonics colour, degrees 1 to 3.
///
/// Coefficients use the standard real-SH ordering (degree 1: `y, z, x`;
/// degree 2: `xy, yz, 2z²-x²-y², xz, x²-y²`; degree 3 follows the 3DGS
/// convention). The degree-0 term stays in [`Gaussian::color`], which stores
/// `0.5 + C0 * dc`; [`Self::shade`] returns the additive rest term for a view
/// direction pointing from the camera toward the primitive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShCoefficients {
    degree: u8,
    rest: [[f32; 3]; SH_REST_COEFFICIENTS],
}

impl ShCoefficients {
    /// Builds coefficients from channel-major rest values, as 3DGS stores them
    /// in PLY `f_rest_*` properties.
    ///
    /// `channel_major[0]` is red, `[1]` green and `[2]` blue; each holds the
    /// first 3, 8 or 15 basis coefficients for degree 1, 2 or 3. Entries beyond
    /// the degree are zeroed. Returns `None` for a degree outside `1..=3` or a
    /// non-finite coefficient.
    #[must_use]
    pub fn from_channel_major(
        degree: u8,
        channel_major: [[f32; SH_REST_COEFFICIENTS]; 3],
    ) -> Option<Self> {
        if !(1..=3).contains(&degree) {
            return None;
        }
        let used = basis_count(degree);
        debug_assert!((1..=SH_MAX_DEGREE).contains(&degree));
        debug_assert!(used <= SH_REST_COEFFICIENTS);
        if channel_major
            .iter()
            .flat_map(|channel| channel.iter().take(used))
            .any(|value| !value.is_finite())
        {
            return None;
        }
        let mut rest = [[0.0_f32; 3]; SH_REST_COEFFICIENTS];
        for channel in 0..3 {
            for basis in 0..used {
                rest[basis][channel] = channel_major[channel][basis];
            }
        }
        Some(Self { degree, rest })
    }

    /// The stored degree, always `1..=3`.
    #[must_use]
    pub const fn degree(self) -> u8 {
        self.degree
    }

    /// Basis-major rest coefficients; entries beyond [`Self::degree`] are zero.
    #[must_use]
    pub const fn rest(&self) -> &[[f32; 3]; SH_REST_COEFFICIENTS] {
        &self.rest
    }

    /// Evaluates the additive RGB contribution for a view direction pointing
    /// from the camera toward the primitive.
    #[must_use]
    pub fn shade(&self, direction: [f32; 3]) -> [f32; 3] {
        self.shade_capped(direction, self.degree)
    }

    /// Evaluates the additive RGB contribution with a backend quality cap.
    ///
    /// `max_degree` caps the stored degree, so a renderer can request degree 1
    /// or 2 while the scene retains full degree-3 coefficients. Degrees above 3
    /// are treated as 3.
    #[must_use]
    pub fn shade_capped(&self, direction: [f32; 3], max_degree: u8) -> [f32; 3] {
        let degree = self.degree.min(max_degree.min(SH_MAX_DEGREE));
        let basis = crate::math::sh_rest_basis(direction, degree);
        let mut colour = [0.0_f32; 3];
        for (weight, coefficients) in basis.iter().zip(self.rest.iter()) {
            for channel in 0..3 {
                colour[channel] += weight * coefficients[channel];
            }
        }
        colour
    }
}

/// Number of rest coefficients used by one colour channel for `degree`.
///
/// Degrees 1, 2 and 3 use 3, 8 and 15 values. Degree 0 has no rest term and
/// degrees above 3 use the full degree-3 layout, matching the widest PLY
/// `f_rest_*` property set this crate writes.
#[must_use]
pub const fn basis_count(degree: u8) -> usize {
    match degree {
        0 => 0,
        1 => 3,
        2 => 8,
        _ => 15,
    }
}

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
/// `0.5 + SH_C0 * dc`. `higher_sh` adds view-dependent degrees 1 to 3.
/// `opacity` is the final alpha in `[0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gaussian {
    pub position: [f32; 3],
    pub scale: [f32; 3],
    pub rotation: [f32; 4],
    pub opacity: f32,
    pub color: [f32; 3],
    pub higher_sh: Option<ShCoefficients>,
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
    pub higher_sh: Option<ShCoefficients>,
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
    Gaussians(GaussianCloud),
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
    /// Highest spherical-harmonics rest degree present; custom loaders and
    /// fixtures may carry degrees 1 to 3.
    pub max_sh_degree: u8,
    /// Whether an opaque mesh set is present.
    pub has_opaque_mesh: bool,
}

/// Compact Structure-of-Arrays (SoA) storage for a Gaussian cloud.
///
/// Core geometry takes 56 bytes per Gaussian (`positions` 12 B, `scales` 12 B,
/// `rotations` 16 B, `opacities` 4 B, `colors` 12 B) compared to 244 bytes per
/// [`Gaussian`] with inline [`ShCoefficients`]. Higher-order SH terms live in a
/// sparse sorted side table so degree-0 scenes pay zero SH memory overhead, and
/// depth sorting streams only the contiguous 12-byte `positions` slice.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GaussianCloud {
    positions: Vec<[f32; 3]>,
    scales: Vec<[f32; 3]>,
    rotations: Vec<[f32; 4]>,
    opacities: Vec<f32>,
    colors: Vec<[f32; 3]>,
    higher_sh: Vec<(u32, ShCoefficients)>,
}

impl GaussianCloud {
    /// Hot SoA byte footprint per Gaussian (positions + scales + rotations + opacities + colors).
    pub const HOT_BYTES_PER_GAUSSIAN: usize = std::mem::size_of::<[f32; 3]>()
        .saturating_add(std::mem::size_of::<[f32; 3]>())
        .saturating_add(std::mem::size_of::<[f32; 4]>())
        .saturating_add(std::mem::size_of::<f32>())
        .saturating_add(std::mem::size_of::<[f32; 3]>());

    /// Creates an empty Gaussian cloud.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            positions: Vec::new(),
            scales: Vec::new(),
            rotations: Vec::new(),
            opacities: Vec::new(),
            colors: Vec::new(),
            higher_sh: Vec::new(),
        }
    }

    /// Creates an empty Gaussian cloud with preallocated capacity for `capacity` Gaussians.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            positions: Vec::with_capacity(capacity),
            scales: Vec::with_capacity(capacity),
            rotations: Vec::with_capacity(capacity),
            opacities: Vec::with_capacity(capacity),
            colors: Vec::with_capacity(capacity),
            higher_sh: Vec::new(),
        }
    }

    /// Reserves capacity for at least `additional` more Gaussians in the hot SoA arrays.
    pub fn reserve(&mut self, additional: usize) {
        self.positions.reserve(additional);
        self.scales.reserve(additional);
        self.rotations.reserve(additional);
        self.opacities.reserve(additional);
        self.colors.reserve(additional);
    }

    /// Fallibly reserves exact capacity for `additional` more Gaussians in the hot SoA arrays.
    pub fn try_reserve_exact(
        &mut self,
        additional: usize,
    ) -> Result<(), std::collections::TryReserveError> {
        self.positions.try_reserve_exact(additional)?;
        self.scales.try_reserve_exact(additional)?;
        self.rotations.try_reserve_exact(additional)?;
        self.opacities.try_reserve_exact(additional)?;
        self.colors.try_reserve_exact(additional)?;
        Ok(())
    }

    /// Appends one [`Gaussian`] to the cloud in SoA layout.
    pub fn push(&mut self, item: Gaussian) {
        let index = self.positions.len();
        self.positions.push(item.position);
        self.scales.push(item.scale);
        self.rotations.push(item.rotation);
        self.opacities.push(item.opacity);
        self.colors.push(item.color);
        if let Some(sh) = item.higher_sh
            && let Ok(idx) = u32::try_from(index)
        {
            self.higher_sh.push((idx, sh));
        }
    }

    /// Shortens the cloud, keeping the first `len` Gaussians.
    pub fn truncate(&mut self, len: usize) {
        self.positions.truncate(len);
        self.scales.truncate(len);
        self.rotations.truncate(len);
        self.opacities.truncate(len);
        self.colors.truncate(len);
        self.higher_sh
            .retain(|&(idx, _)| usize::try_from(idx).is_ok_and(|i| i < len));
    }

    /// Converts an owned AoS vector of [`Gaussian`] primitives into compact SoA storage.
    #[must_use]
    pub fn from_vec(items: Vec<Gaussian>) -> Self {
        Self::from_gaussians(&items)
    }

    /// Converts an AoS slice of [`Gaussian`] primitives into compact SoA storage.
    #[must_use]
    pub fn from_gaussians(items: &[Gaussian]) -> Self {
        let len = items.len();
        debug_assert!(u32::try_from(len).is_ok());
        if len == 0 {
            return Self::new();
        }
        let mut positions = vec![[0.0_f32; 3]; len];
        let mut scales = vec![[0.0_f32; 3]; len];
        let mut rotations = vec![[0.0_f32; 4]; len];
        let mut opacities = vec![0.0_f32; len];
        let mut colors = vec![[0.0_f32; 3]; len];
        let threads = crate::sort::worker_thread_count(len, 65_536);
        let higher_sh = if threads <= 1 {
            let mut sh_table = Vec::new();
            for (index, item) in items.iter().enumerate() {
                positions[index] = item.position;
                scales[index] = item.scale;
                rotations[index] = item.rotation;
                opacities[index] = item.opacity;
                colors[index] = item.color;
                if let Some(sh) = item.higher_sh
                    && let Ok(idx) = u32::try_from(index)
                    && sh_table.len() < len
                {
                    sh_table.push((idx, sh));
                }
            }
            sh_table
        } else {
            let chunk = len.div_ceil(threads);
            let mut sh_parts: Vec<Vec<(u32, ShCoefficients)>> = Vec::with_capacity(threads);
            std::thread::scope(|scope| {
                let mut handles = Vec::with_capacity(threads);
                for (
                    chunk_index,
                    ((((item_chunk, pos_chunk), scale_chunk), rot_chunk), (op_chunk, col_chunk)),
                ) in items
                    .chunks(chunk)
                    .zip(positions.chunks_mut(chunk))
                    .zip(scales.chunks_mut(chunk))
                    .zip(rotations.chunks_mut(chunk))
                    .zip(opacities.chunks_mut(chunk).zip(colors.chunks_mut(chunk)))
                    .enumerate()
                {
                    let base = chunk_index.saturating_mul(chunk);
                    handles.push(scope.spawn(move || {
                        let max_local = item_chunk.len();
                        let mut local_sh = Vec::new();
                        for (offset, item) in item_chunk.iter().enumerate() {
                            pos_chunk[offset] = item.position;
                            scale_chunk[offset] = item.scale;
                            rot_chunk[offset] = item.rotation;
                            op_chunk[offset] = item.opacity;
                            col_chunk[offset] = item.color;
                            if let Some(sh) = item.higher_sh
                                && let Ok(idx) = u32::try_from(base.saturating_add(offset))
                                && local_sh.len() < max_local
                            {
                                local_sh.push((idx, sh));
                            }
                        }
                        local_sh
                    }));
                }
                for handle in handles {
                    if let Ok(part) = handle.join() {
                        sh_parts.push(part);
                    }
                }
            });
            let total_sh: usize = sh_parts.iter().map(Vec::len).sum();
            let mut sh_table = Vec::with_capacity(total_sh);
            for part in sh_parts {
                sh_table.extend(part);
            }
            sh_table
        };
        debug_assert_eq!(positions.len(), len);
        Self {
            positions,
            scales,
            rotations,
            opacities,
            colors,
            higher_sh,
        }
    }

    /// Reconstructs AoS [`Gaussian`] values in submission order.
    #[must_use]
    pub fn to_vec(&self) -> Vec<Gaussian> {
        self.iter().collect()
    }

    /// Reconstructs AoS [`Gaussian`] values in submission order.
    #[must_use]
    pub fn to_gaussians(&self) -> Vec<Gaussian> {
        self.to_vec()
    }

    /// Reconstructs the [`Gaussian`] at `index`, or `None` if out of bounds.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<Gaussian> {
        let position = *self.positions.get(index)?;
        let scale = *self.scales.get(index)?;
        let rotation = *self.rotations.get(index)?;
        let opacity = *self.opacities.get(index)?;
        let color = *self.colors.get(index)?;
        let higher_sh = self.higher_sh(index).copied();
        Some(Gaussian {
            position,
            scale,
            rotation,
            opacity,
            color,
            higher_sh,
        })
    }

    /// Sequential iterator over reconstructed [`Gaussian`] values in submission order.
    #[must_use]
    pub fn iter(&self) -> GaussianCloudIter<'_> {
        GaussianCloudIter {
            cloud: self,
            index: 0,
            sh_cursor: 0,
        }
    }

    /// Number of Gaussians stored in this cloud.
    #[must_use]
    pub fn len(&self) -> usize {
        self.positions.len()
    }

    /// Whether the cloud contains no Gaussians.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    /// Contiguous world-space positions (12 bytes per Gaussian).
    #[must_use]
    pub fn positions(&self) -> &[[f32; 3]] {
        &self.positions
    }

    /// Contiguous linear world-space scales (12 bytes per Gaussian).
    #[must_use]
    pub fn scales(&self) -> &[[f32; 3]] {
        &self.scales
    }

    /// Contiguous `[x, y, z, w]` quaternions (16 bytes per Gaussian).
    #[must_use]
    pub fn rotations(&self) -> &[[f32; 4]] {
        &self.rotations
    }

    /// Contiguous final opacities (4 bytes per Gaussian).
    #[must_use]
    pub fn opacities(&self) -> &[f32] {
        &self.opacities
    }

    /// Contiguous linear RGB base colours (12 bytes per Gaussian).
    #[must_use]
    pub fn colors(&self) -> &[[f32; 3]] {
        &self.colors
    }

    /// Whether any Gaussian in the cloud carries higher-order SH coefficients.
    #[must_use]
    pub fn has_higher_sh(&self) -> bool {
        !self.higher_sh.is_empty()
    }

    /// Highest spherical-harmonics degree carried by any Gaussian in this cloud.
    #[must_use]
    pub fn max_sh_degree(&self) -> u8 {
        self.higher_sh
            .iter()
            .map(|(_, sh)| sh.degree())
            .max()
            .unwrap_or(0)
    }

    /// Looks up higher-order SH coefficients for primitive `index`.
    #[must_use]
    pub fn higher_sh(&self, index: usize) -> Option<&ShCoefficients> {
        let key = u32::try_from(index).ok()?;
        self.higher_sh_for(key)
    }

    /// Looks up higher-order SH coefficients for primitive `index`.
    #[must_use]
    pub fn higher_sh_for(&self, index: u32) -> Option<&ShCoefficients> {
        if self.higher_sh.is_empty() {
            return None;
        }
        let pos = self
            .higher_sh
            .binary_search_by_key(&index, |&(key, _)| key)
            .ok()?;
        self.higher_sh.get(pos).map(|(_, sh)| sh)
    }

    /// Heap bytes occupied by the SoA buffers and sparse SH side table.
    #[must_use]
    pub fn memory_bytes(&self) -> usize {
        self.positions
            .len()
            .saturating_mul(std::mem::size_of::<[f32; 3]>())
            .saturating_add(
                self.scales
                    .len()
                    .saturating_mul(std::mem::size_of::<[f32; 3]>()),
            )
            .saturating_add(
                self.rotations
                    .len()
                    .saturating_mul(std::mem::size_of::<[f32; 4]>()),
            )
            .saturating_add(
                self.opacities
                    .len()
                    .saturating_mul(std::mem::size_of::<f32>()),
            )
            .saturating_add(
                self.colors
                    .len()
                    .saturating_mul(std::mem::size_of::<[f32; 3]>()),
            )
            .saturating_add(
                self.higher_sh
                    .len()
                    .saturating_mul(std::mem::size_of::<(u32, ShCoefficients)>()),
            )
    }
}

/// Sequential iterator yielding reconstructed [`Gaussian`] values from a [`GaussianCloud`].
#[derive(Clone, Debug)]
pub struct GaussianCloudIter<'a> {
    cloud: &'a GaussianCloud,
    index: usize,
    sh_cursor: usize,
}

impl Iterator for GaussianCloudIter<'_> {
    type Item = Gaussian;

    fn next(&mut self) -> Option<Self::Item> {
        let index = self.index;
        debug_assert!(self.cloud.positions.len() == self.cloud.scales.len());
        let position = *self.cloud.positions.get(index)?;
        let scale = *self.cloud.scales.get(index)?;
        let rotation = *self.cloud.rotations.get(index)?;
        let opacity = *self.cloud.opacities.get(index)?;
        let color = *self.cloud.colors.get(index)?;
        self.index = index.saturating_add(1);
        debug_assert!(self.index <= self.cloud.positions.len());
        let higher_sh = match self.cloud.higher_sh.get(self.sh_cursor) {
            Some(&(sh_index, sh)) if usize::try_from(sh_index).ok() == Some(index) => {
                self.sh_cursor = self.sh_cursor.saturating_add(1);
                Some(sh)
            }
            _ => None,
        };
        Some(Gaussian {
            position,
            scale,
            rotation,
            opacity,
            color,
            higher_sh,
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.cloud.positions.len().saturating_sub(self.index);
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for GaussianCloudIter<'_> {}
impl std::iter::FusedIterator for GaussianCloudIter<'_> {}

impl<'a> IntoIterator for &'a GaussianCloud {
    type Item = Gaussian;
    type IntoIter = GaussianCloudIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl From<Vec<Gaussian>> for GaussianCloud {
    fn from(items: Vec<Gaussian>) -> Self {
        Self::from_vec(items)
    }
}

impl From<&[Gaussian]> for GaussianCloud {
    fn from(items: &[Gaussian]) -> Self {
        Self::from_gaussians(items)
    }
}

impl FromIterator<Gaussian> for GaussianCloud {
    fn from_iter<T: IntoIterator<Item = Gaussian>>(iter: T) -> Self {
        let iter = iter.into_iter();
        let (lower, _) = iter.size_hint();
        let mut cloud = Self::with_capacity(lower);
        for item in iter {
            cloud.push(item);
        }
        cloud
    }
}

/// A renderer-neutral splat scene.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SplatScene {
    sets: Vec<PrimitiveSet>,
}

impl SplatScene {
    /// Creates an empty scene.
    #[must_use]
    pub const fn new() -> Self {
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

    /// Compact SoA [`GaussianCloud`] for Gaussian set `set_index`, if present.
    #[must_use]
    pub fn gaussian_cloud(&self, set_index: usize) -> Option<&GaussianCloud> {
        match self.sets.get(set_index) {
            Some(PrimitiveSet::Gaussians(cloud)) => Some(cloud),
            _ => None,
        }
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
        debug_assert!(!capabilities.needs_sort && !capabilities.needs_blending);
        for set in &self.sets {
            capabilities.needs_sort |= set.kind().needs_sort();
            capabilities.needs_blending |= set.kind().needs_blending();
            capabilities.has_opaque_mesh |= matches!(set, PrimitiveSet::Mesh(_));
            let degree = match set {
                PrimitiveSet::Gaussians(cloud) => cloud.max_sh_degree(),
                PrimitiveSet::SoftTriangles(items) => items
                    .iter()
                    .filter_map(|item| item.higher_sh.map(ShCoefficients::degree))
                    .max()
                    .unwrap_or(0),
                PrimitiveSet::Mesh(_) => 0,
            };
            capabilities.max_sh_degree = capabilities.max_sh_degree.max(degree);
        }
        debug_assert!(capabilities.max_sh_degree <= SH_MAX_DEGREE);
        capabilities
    }
}

impl From<PrimitiveSet> for SplatScene {
    fn from(set: PrimitiveSet) -> Self {
        Self::new().with_set(set)
    }
}
