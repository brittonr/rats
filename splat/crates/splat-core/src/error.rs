//! Typed errors shared by loaders, exporters and CPU rasterizers.

use crate::primitive::PrimitiveKind;

/// Every failure mode of the shared core is typed; malformed input never panics.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SplatError {
    #[error("input is {actual} bytes, over the {limit}-byte budget")]
    InputTooLarge { limit: u64, actual: u64 },
    #[error("header is larger than the {limit}-byte budget")]
    HeaderTooLarge { limit: u64 },
    #[error("declared {count} primitives exceeds the {limit} budget")]
    PrimitiveBudgetExceeded { count: u64, limit: u64 },
    #[error("declared {count} vertices exceeds the {limit} budget")]
    VertexBudgetExceeded { count: u64, limit: u64 },
    #[error("declared {count} faces exceeds the {limit} budget")]
    FaceBudgetExceeded { count: u64, limit: u64 },
    #[error("malformed {format} data: {detail}")]
    Malformed {
        format: &'static str,
        detail: String,
    },
    #[error("unsupported {format} feature: {detail}")]
    Unsupported {
        format: &'static str,
        detail: String,
    },
    #[error("truncated {format} payload: need {needed} bytes, have {available}")]
    Truncated {
        format: &'static str,
        needed: u64,
        available: u64,
    },
    #[error("index {index} is out of range for {count} entries")]
    IndexOutOfRange { index: u32, count: u32 },
    #[error("non-finite value in primitive {index}")]
    NonFinite { index: u32 },
    #[error("invalid viewport {width}x{height}")]
    InvalidViewport { width: u32, height: u32 },
    #[error("viewport needs {pixels} pixels, over the {limit}-pixel budget")]
    PixelBudgetExceeded { pixels: u64, limit: u64 },
    #[error("invalid camera: {detail}")]
    InvalidCamera { detail: &'static str },
    #[error("invalid chunking: {detail}")]
    InvalidChunking { detail: &'static str },
    #[error("decompression failed: {detail}")]
    Decompression { detail: String },
    #[error("scene export does not support a {kind:?} set")]
    UnsupportedExport { kind: PrimitiveKind },
}
