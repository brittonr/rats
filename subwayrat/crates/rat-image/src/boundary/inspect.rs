use image::{AnimationDecoder as _, ImageDecoder as _};

pub(super) fn source(
    data: &[u8],
    profile: &super::TerminalImageLimits,
) -> Result<super::InspectedSource, super::TerminalImageError> {
    debug_assert!(!data.is_empty());
    debug_assert!(profile.values.max_decoded_bytes > 0);
    let image_format = image::guess_format(data).map_err(|_| unsupported_format())?;
    let format = map_format(image_format).ok_or_else(unsupported_format)?;
    if !profile.admits_format(format) {
        return Err(unsupported_format());
    }
    let mut reader = image::ImageReader::with_format(std::io::Cursor::new(data), image_format);
    let mut metadata_budget_bytes = image::Limits::no_limits();
    metadata_budget_bytes.max_alloc = Some(profile.values.max_decoded_bytes);
    reader.limits(metadata_budget_bytes);
    let (width, height) = reader.into_dimensions().map_err(|_| decode_failed())?;
    validate_source_dimensions(SourceDimensions { width, height }, profile)?;
    reject_animation(data, format, profile)?;
    Ok(super::InspectedSource {
        format,
        image_format,
        width,
        height,
    })
}

fn reject_animation(
    data: &[u8],
    format: super::TerminalImageFormat,
    profile: &super::TerminalImageLimits,
) -> Result<(), super::TerminalImageError> {
    match format {
        super::TerminalImageFormat::Gif => reject_gif_animation(data, profile),
        super::TerminalImageFormat::WebP => reject_webp_animation(data),
        super::TerminalImageFormat::Png | super::TerminalImageFormat::Jpeg => Ok(()),
    }
}
fn reject_gif_animation(
    data: &[u8],
    profile: &super::TerminalImageLimits,
) -> Result<(), super::TerminalImageError> {
    let reader = std::io::BufReader::new(std::io::Cursor::new(data));
    let mut decoder = image::codecs::gif::GifDecoder::new(reader).map_err(|_| decode_failed())?;
    decoder
        .set_limits(super::limits::decoder_resource_profile(profile))
        .map_err(|_| decoded_budget())?;
    let mut frames = decoder.into_frames();
    frames
        .next()
        .ok_or_else(decode_failed)?
        .map_err(|_| decode_failed())?;
    if let Some(second) = frames.next() {
        second.map_err(|_| decode_failed())?;
        return Err(unsupported_format());
    }
    Ok(())
}
fn reject_webp_animation(data: &[u8]) -> Result<(), super::TerminalImageError> {
    let reader = std::io::BufReader::new(std::io::Cursor::new(data));
    let decoder = image::codecs::webp::WebPDecoder::new(reader).map_err(|_| decode_failed())?;
    if decoder.has_animation() {
        Err(unsupported_format())
    } else {
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
struct SourceDimensions {
    width: u32,
    height: u32,
}
fn validate_source_dimensions(
    dimensions: SourceDimensions,
    profile: &super::TerminalImageLimits,
) -> Result<(), super::TerminalImageError> {
    debug_assert!(profile.values.max_source_width > 0);
    debug_assert!(profile.values.max_source_height > 0);
    if dimensions.width == 0 || dimensions.height == 0 {
        return Err(decode_failed());
    }
    source_over(
        LimitMeasure {
            observed: u64::from(dimensions.width),
            allowed: u64::from(profile.values.max_source_width),
        },
        super::TerminalImageLimitClass::SourceWidth,
    )?;
    source_over(
        LimitMeasure {
            observed: u64::from(dimensions.height),
            allowed: u64::from(profile.values.max_source_height),
        },
        super::TerminalImageLimitClass::SourceHeight,
    )?;
    let pixels = u64::from(dimensions.width)
        .checked_mul(u64::from(dimensions.height))
        .ok_or_else(decoded_budget)?;
    source_over(
        LimitMeasure {
            observed: pixels,
            allowed: profile.values.max_source_pixels,
        },
        super::TerminalImageLimitClass::SourcePixels,
    )?;
    let decoded_bytes = pixels.checked_mul(4).ok_or_else(decoded_budget)?;
    if decoded_bytes > profile.values.max_decoded_bytes {
        return Err(super::TerminalImageError::measured(
            super::TerminalImageErrorCode::DecodedBudgetExceeded,
            super::TerminalImageLimitClass::DecodedBytes,
            decoded_bytes,
            profile.values.max_decoded_bytes,
        ));
    }
    Ok(())
}
#[derive(Debug, Clone, Copy)]
struct LimitMeasure {
    observed: u64,
    allowed: u64,
}
fn source_over(
    measure: LimitMeasure,
    class: super::TerminalImageLimitClass,
) -> Result<(), super::TerminalImageError> {
    if measure.observed > measure.allowed {
        Err(super::TerminalImageError::measured(
            super::TerminalImageErrorCode::SourceDimensionsExceeded,
            class,
            measure.observed,
            measure.allowed,
        ))
    } else {
        Ok(())
    }
}
fn map_format(format: image::ImageFormat) -> Option<super::TerminalImageFormat> {
    [
        (image::ImageFormat::Png, super::TerminalImageFormat::Png),
        (image::ImageFormat::Jpeg, super::TerminalImageFormat::Jpeg),
        (image::ImageFormat::Gif, super::TerminalImageFormat::Gif),
        (image::ImageFormat::WebP, super::TerminalImageFormat::WebP),
    ]
    .into_iter()
    .find_map(|(candidate, mapped)| (format == candidate).then_some(mapped))
}
const fn unsupported_format() -> super::TerminalImageError {
    super::TerminalImageError::plain(super::TerminalImageErrorCode::UnsupportedFormat)
}
const fn decode_failed() -> super::TerminalImageError {
    super::TerminalImageError::plain(super::TerminalImageErrorCode::DecodeFailed)
}
const fn decoded_budget() -> super::TerminalImageError {
    super::TerminalImageError::plain(super::TerminalImageErrorCode::DecodedBudgetExceeded)
}
