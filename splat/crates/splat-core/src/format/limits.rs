//! Explicit resource budgets for every loader.

/// Hard bounds applied before allocation or parsing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoadLimits {
    /// Maximum encoded input length.
    pub max_input_bytes: u64,
    /// Maximum decompressed payload (SPZ and any future container).
    pub max_decompressed_bytes: u64,
    /// Maximum number of Gaussians, soft triangles, or faces.
    pub max_primitives: u64,
    /// Maximum mesh vertex count.
    pub max_vertices: u64,
    /// Maximum mesh face count.
    pub max_faces: u64,
    /// Maximum header length for text and PLY formats.
    pub max_header_bytes: u64,
}

impl Default for LoadLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 64 * 1024 * 1024,
            max_decompressed_bytes: 512 * 1024 * 1024,
            max_primitives: 8_000_000,
            max_vertices: 8_000_000,
            max_faces: 16_000_000,
            max_header_bytes: 64 * 1024,
        }
    }
}

impl LoadLimits {
    pub(crate) fn check_input_len(self, length: usize) -> Result<(), crate::error::SplatError> {
        let actual = length as u64;
        if actual > self.max_input_bytes {
            return Err(crate::error::SplatError::InputTooLarge {
                limit: self.max_input_bytes,
                actual,
            });
        }
        Ok(())
    }
}
