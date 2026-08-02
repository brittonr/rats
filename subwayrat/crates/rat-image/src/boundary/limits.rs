const RGBA_BYTES_PER_PIXEL: u64 = 4;
const DECODE_RESERVE_BYTES_PER_PIXEL: u64 = 16;
const HARD_MAX_ENCODED_BYTES: u64 = 33_554_432;
const HARD_MAX_TERMINAL_DIMENSION: u16 = 1_024;
const HARD_MAX_TERMINAL_CELLS: u64 = 262_144;
const HARD_MAX_SOURCE_DIMENSION: u32 = 32_768;
const HARD_MAX_SOURCE_PIXELS: u64 = 268_435_456;
const HARD_MAX_DECODED_BYTES: u64 = 536_870_912;
const HARD_MAX_PREPARED_BYTES: u64 = 134_217_728;
const HARD_MAX_CHUNKS: u64 = 32_768;
const HARD_MAX_PALETTE_COLORS: u16 = 255;
const HARD_MAX_WORK_UNITS: u64 = 1_000_000_000;

pub(super) fn try_new(
    values: super::TerminalImageLimitInput,
    protocols: &[crate::ImageProtocol],
    formats: &[super::TerminalImageFormat],
) -> Result<super::TerminalImageLimits, super::TerminalImageError> {
    validate_values(values)?;
    let protocol_bits = protocol_mask(protocols);
    let format_bits = format_mask(formats);
    if protocol_bits == 0 || format_bits == 0 {
        return Err(invalid_profile());
    }
    Ok(super::TerminalImageLimits {
        values,
        protocols: protocol_bits,
        formats: format_bits,
    })
}
fn validate_values(v: super::TerminalImageLimitInput) -> Result<(), super::TerminalImageError> {
    validate_input_and_terminal(v)?;
    validate_source(v)?;
    validate_output(v)?;
    validate_relations(v)
}
fn validate_input_and_terminal(
    v: super::TerminalImageLimitInput,
) -> Result<(), super::TerminalImageError> {
    let is_valid = v.max_encoded_bytes > 0
        && v.max_encoded_bytes <= HARD_MAX_ENCODED_BYTES
        && v.max_terminal_width > 0
        && v.max_terminal_width <= HARD_MAX_TERMINAL_DIMENSION
        && v.max_terminal_height > 0
        && v.max_terminal_height <= HARD_MAX_TERMINAL_DIMENSION
        && v.max_terminal_cells > 0
        && v.max_terminal_cells <= HARD_MAX_TERMINAL_CELLS;
    if is_valid {
        Ok(())
    } else {
        Err(invalid_profile())
    }
}
fn validate_source(v: super::TerminalImageLimitInput) -> Result<(), super::TerminalImageError> {
    let is_valid = v.max_source_width > 0
        && v.max_source_width <= HARD_MAX_SOURCE_DIMENSION
        && v.max_source_height > 0
        && v.max_source_height <= HARD_MAX_SOURCE_DIMENSION
        && v.max_source_pixels > 0
        && v.max_source_pixels <= HARD_MAX_SOURCE_PIXELS
        && v.max_decoded_bytes > 0
        && v.max_decoded_bytes <= HARD_MAX_DECODED_BYTES;
    if is_valid {
        Ok(())
    } else {
        Err(invalid_profile())
    }
}
fn validate_output(v: super::TerminalImageLimitInput) -> Result<(), super::TerminalImageError> {
    let is_valid = v.max_prepared_bytes > 0
        && v.max_prepared_bytes <= HARD_MAX_PREPARED_BYTES
        && v.max_chunks > 0
        && v.max_chunks <= HARD_MAX_CHUNKS
        && v.max_palette_colors > 0
        && v.max_palette_colors <= HARD_MAX_PALETTE_COLORS
        && v.max_work_units > 0
        && v.max_work_units <= HARD_MAX_WORK_UNITS;
    if is_valid {
        Ok(())
    } else {
        Err(invalid_profile())
    }
}
fn validate_relations(v: super::TerminalImageLimitInput) -> Result<(), super::TerminalImageError> {
    validate_terminal_relation(v)?;
    validate_source_relation(v)
}
fn validate_terminal_relation(
    v: super::TerminalImageLimitInput,
) -> Result<(), super::TerminalImageError> {
    let product = u64::from(v.max_terminal_width)
        .checked_mul(u64::from(v.max_terminal_height))
        .ok_or_else(invalid_profile)?;
    if v.max_terminal_cells > product {
        Err(invalid_profile())
    } else {
        Ok(())
    }
}
fn validate_source_relation(
    v: super::TerminalImageLimitInput,
) -> Result<(), super::TerminalImageError> {
    let product = u64::from(v.max_source_width)
        .checked_mul(u64::from(v.max_source_height))
        .ok_or_else(invalid_profile)?;
    let rgba_bytes = v
        .max_source_pixels
        .checked_mul(RGBA_BYTES_PER_PIXEL)
        .ok_or_else(invalid_profile)?;
    if v.max_source_pixels > product || v.max_decoded_bytes < rgba_bytes {
        Err(invalid_profile())
    } else {
        Ok(())
    }
}

const fn invalid_profile() -> super::TerminalImageError {
    super::TerminalImageError::plain(super::TerminalImageErrorCode::InvalidLimits)
}
fn protocol_mask(protocols: &[crate::ImageProtocol]) -> u8 {
    protocols
        .iter()
        .fold(0, |mask, protocol| mask | protocol_bit(*protocol))
}
pub(super) const fn protocol_bit(protocol: crate::ImageProtocol) -> u8 {
    match protocol {
        crate::ImageProtocol::Kitty => 1,
        crate::ImageProtocol::Iterm2 => 2,
        crate::ImageProtocol::Sixel => 4,
        crate::ImageProtocol::None => 8,
    }
}
fn format_mask(formats: &[super::TerminalImageFormat]) -> u8 {
    formats
        .iter()
        .fold(0, |mask, format| mask | format_bit(*format))
}
pub(super) const fn format_bit(format: super::TerminalImageFormat) -> u8 {
    match format {
        super::TerminalImageFormat::Png => 1,
        super::TerminalImageFormat::Jpeg => 2,
        super::TerminalImageFormat::Gif => 4,
        super::TerminalImageFormat::WebP => 8,
    }
}

pub(crate) fn decoder_resource_profile(profile: &super::TerminalImageLimits) -> image::Limits {
    let mut resource_profile = image::Limits::no_limits();
    resource_profile.max_image_width = Some(profile.values.max_source_width);
    resource_profile.max_image_height = Some(profile.values.max_source_height);
    resource_profile.max_alloc = Some(profile.values.max_decoded_bytes);
    resource_profile
}
pub(crate) const fn values(profile: &super::TerminalImageLimits) -> super::TerminalImageLimitInput {
    profile.values
}
pub(crate) fn check_output(
    byte_count: usize,
    profile: &super::TerminalImageLimits,
) -> Result<(), super::TerminalImageError> {
    let observed = u64::try_from(byte_count).map_err(|_| output_budget())?;
    if observed > profile.values.max_prepared_bytes {
        Err(super::TerminalImageError::measured(
            super::TerminalImageErrorCode::OutputBudgetExceeded,
            super::TerminalImageLimitClass::PreparedBytes,
            observed,
            profile.values.max_prepared_bytes,
        ))
    } else {
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct DecodePixelCounts {
    pub source: u64,
    pub target: u64,
}
pub(crate) fn checked_decode_reserve(
    counts: DecodePixelCounts,
    profile: &super::TerminalImageLimits,
) -> Result<(), super::TerminalImageError> {
    let observed = decode_reserve_bytes(counts)?;
    if observed > profile.values.max_decoded_bytes {
        Err(super::TerminalImageError::measured(
            super::TerminalImageErrorCode::DecodedBudgetExceeded,
            super::TerminalImageLimitClass::DecodedBytes,
            observed,
            profile.values.max_decoded_bytes,
        ))
    } else {
        Ok(())
    }
}
fn decode_reserve_bytes(counts: DecodePixelCounts) -> Result<u64, super::TerminalImageError> {
    let histogram = histogram_bytes()?;
    let pixels = pixel_storage_bytes(counts)?;
    pixels.checked_add(histogram).ok_or_else(decoded_budget)
}
fn pixel_storage_bytes(counts: DecodePixelCounts) -> Result<u64, super::TerminalImageError> {
    let index_bytes =
        u64::try_from(std::mem::size_of::<Option<usize>>()).map_err(|_| decoded_budget())?;
    let target_stride = RGBA_BYTES_PER_PIXEL
        .checked_add(index_bytes)
        .ok_or_else(decoded_budget)?;
    let source_bytes = counts
        .source
        .checked_mul(DECODE_RESERVE_BYTES_PER_PIXEL)
        .ok_or_else(decoded_budget)?;
    let target_bytes = counts
        .target
        .checked_mul(target_stride)
        .ok_or_else(decoded_budget)?;
    source_bytes
        .checked_add(target_bytes)
        .ok_or_else(decoded_budget)
}
fn histogram_bytes() -> Result<u64, super::TerminalImageError> {
    let entries = u64::try_from(crate::QUANTIZED_COLOR_COUNT).map_err(|_| decoded_budget())?;
    let entry_bytes = u64::try_from(std::mem::size_of::<usize>()).map_err(|_| decoded_budget())?;
    entries.checked_mul(entry_bytes).ok_or_else(decoded_budget)
}
const fn output_budget() -> super::TerminalImageError {
    super::TerminalImageError::plain(super::TerminalImageErrorCode::OutputBudgetExceeded)
}
const fn decoded_budget() -> super::TerminalImageError {
    super::TerminalImageError::plain(super::TerminalImageErrorCode::DecodedBudgetExceeded)
}
