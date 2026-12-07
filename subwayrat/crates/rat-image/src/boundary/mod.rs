pub(crate) mod inspect;
pub(crate) mod limits;
pub(crate) mod preparation;

pub use preparation::{prepare_terminal_image, write_prepared_terminal_image};

/// Stable encoded image formats admitted by the checked boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalImageFormat {
    Png,
    Jpeg,
    Gif,
    WebP,
}

/// Public construction input; the validated profile stores these values privately.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalImageLimitInput {
    pub max_encoded_bytes: u64,
    pub max_terminal_width: u16,
    pub max_terminal_height: u16,
    pub max_terminal_cells: u64,
    pub max_source_width: u32,
    pub max_source_height: u32,
    pub max_source_pixels: u64,
    pub max_decoded_bytes: u64,
    pub max_prepared_bytes: u64,
    pub max_chunks: u64,
    pub max_palette_colors: u16,
    pub max_work_units: u64,
}

/// Content-free resource coordinate used by diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalImageLimitClass {
    EncodedBytes,
    TerminalWidth,
    TerminalHeight,
    TerminalCells,
    SourceWidth,
    SourceHeight,
    SourcePixels,
    DecodedBytes,
    PreparedBytes,
    Chunks,
    PaletteColors,
    WorkUnits,
}

/// Stable failure classes. Dependency errors and input content are never retained.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalImageErrorCode {
    InvalidLimits,
    InvalidRequest,
    EmptyInput,
    OversizedInput,
    UnsupportedProtocol,
    UnsupportedFormat,
    SourceDimensionsExceeded,
    DecodeFailed,
    DecodedBudgetExceeded,
    PreparationFailed,
    OutputBudgetExceeded,
    WriterFailed,
    WriterUnsupported,
    WriterDenied,
}

/// A bounded, content-free checked diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalImageError {
    code: TerminalImageErrorCode,
    limit: Option<TerminalImageLimitClass>,
    observed: Option<u64>,
    allowed: Option<u64>,
}
impl TerminalImageError {
    pub const fn code(&self) -> TerminalImageErrorCode {
        self.code
    }
    pub const fn limit(&self) -> Option<TerminalImageLimitClass> {
        self.limit
    }
    pub const fn observed(&self) -> Option<u64> {
        self.observed
    }
    pub const fn allowed(&self) -> Option<u64> {
        self.allowed
    }
    pub(crate) const fn plain(code: TerminalImageErrorCode) -> Self {
        Self {
            code,
            limit: None,
            observed: None,
            allowed: None,
        }
    }
    pub(crate) const fn measured(
        code: TerminalImageErrorCode,
        limit: TerminalImageLimitClass,
        observed: u64,
        allowed: u64,
    ) -> Self {
        Self {
            code,
            limit: Some(limit),
            observed: Some(observed),
            allowed: Some(allowed),
        }
    }
}

/// A fully validated finite profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalImageLimits {
    pub(super) values: TerminalImageLimitInput,
    pub(super) protocols: u8,
    pub(super) formats: u8,
}
impl TerminalImageLimits {
    pub fn try_new(
        values: TerminalImageLimitInput,
        protocols: &[crate::ImageProtocol],
        formats: &[TerminalImageFormat],
    ) -> Result<Self, TerminalImageError> {
        limits::try_new(values, protocols, formats)
    }
    pub const fn conservative() -> Self {
        Self {
            values: TerminalImageLimitInput {
                max_encoded_bytes: 8_388_608,
                max_terminal_width: 256,
                max_terminal_height: 128,
                max_terminal_cells: 32_768,
                max_source_width: 8_192,
                max_source_height: 8_192,
                max_source_pixels: 16_777_216,
                max_decoded_bytes: 134_217_728,
                max_prepared_bytes: 33_554_432,
                max_chunks: 8_192,
                max_palette_colors: 255,
                max_work_units: 250_000_000,
            },
            protocols: 15,
            formats: 15,
        }
    }
    pub const fn values(&self) -> TerminalImageLimitInput {
        self.values
    }
    pub(super) const fn admits_protocol(&self, protocol: crate::ImageProtocol) -> bool {
        self.protocols & limits::protocol_bit(protocol) != 0
    }
    pub(super) const fn admits_format(&self, format: TerminalImageFormat) -> bool {
        self.formats & limits::format_bit(format) != 0
    }
}
impl Default for TerminalImageLimits {
    fn default() -> Self {
        Self::conservative()
    }
}

/// Checked preparation input. The caller retains ownership of the encoded bytes.
#[derive(Debug, Clone, Copy)]
pub struct CheckedTerminalImageRequest<'a> {
    pub data: &'a [u8],
    pub protocol: crate::ImageProtocol,
    pub bounds: crate::TerminalImageBounds,
}

/// Complete protocol bytes admitted before any external effect.
#[derive(Clone, PartialEq, Eq)]
pub struct PreparedTerminalImage {
    pub(crate) protocol: crate::ImageProtocol,
    pub(crate) rows: crate::TerminalImageRows,
    pub(crate) source_format: Option<TerminalImageFormat>,
    pub(crate) source_width: Option<u32>,
    pub(crate) source_height: Option<u32>,
    pub(crate) byte_count: u64,
    pub(crate) bytes: Vec<u8>,
}
impl std::fmt::Debug for PreparedTerminalImage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PreparedTerminalImage")
            .field("protocol", &self.protocol)
            .field("rows", &self.rows)
            .field("source_format", &self.source_format)
            .field("source_width", &self.source_width)
            .field("source_height", &self.source_height)
            .field("prepared_bytes", &self.byte_count)
            .finish()
    }
}
impl PreparedTerminalImage {
    pub const fn protocol(&self) -> crate::ImageProtocol {
        self.protocol
    }
    pub const fn rows(&self) -> crate::TerminalImageRows {
        self.rows
    }
    pub const fn source_format(&self) -> Option<TerminalImageFormat> {
        self.source_format
    }
    pub const fn source_dimensions(&self) -> Option<(u32, u32)> {
        match (self.source_width, self.source_height) {
            (Some(width), Some(height)) => Some((width, height)),
            _ => None,
        }
    }
    pub const fn prepared_bytes(&self) -> u64 {
        self.byte_count
    }
    #[cfg(test)]
    pub(crate) fn test_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// External writer result, including whether a failed effect may be partial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalImageWriteOutcome {
    pub rows: crate::TerminalImageRows,
    pub bytes_written: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalImageWriteError {
    pub(super) code: TerminalImageErrorCode,
    pub(super) bytes_written: u64,
}
impl TerminalImageWriteError {
    pub const fn code(&self) -> TerminalImageErrorCode {
        self.code
    }
    pub const fn bytes_written(&self) -> u64 {
        self.bytes_written
    }
    pub const fn may_be_partial(&self) -> bool {
        self.bytes_written != 0
    }
}

/// Current caller-owned writer capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalImageWriterCapability {
    Available,
    Unsupported,
    Denied,
}

/// Pure decision made before an application invokes a supplied writer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalImageWriteReadiness {
    Ready,
    Unsupported(TerminalImageError),
    Denied(TerminalImageError),
}

/// Evaluates an explicit writer capability without acquiring a terminal.
pub const fn evaluate_terminal_image_writer(
    capability: TerminalImageWriterCapability,
) -> TerminalImageWriteReadiness {
    match capability {
        TerminalImageWriterCapability::Available => TerminalImageWriteReadiness::Ready,
        TerminalImageWriterCapability::Unsupported => TerminalImageWriteReadiness::Unsupported(
            TerminalImageError::plain(TerminalImageErrorCode::WriterUnsupported),
        ),
        TerminalImageWriterCapability::Denied => TerminalImageWriteReadiness::Denied(
            TerminalImageError::plain(TerminalImageErrorCode::WriterDenied),
        ),
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct InspectedSource {
    pub(crate) format: TerminalImageFormat,
    pub(crate) image_format: image::ImageFormat,
    pub(crate) width: u32,
    pub(crate) height: u32,
}
