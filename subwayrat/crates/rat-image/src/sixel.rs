use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PixelBounds {
    width: u32,
    height: u32,
}
#[derive(Debug, Clone, Copy)]
struct BandRequest<'a> {
    indices: &'a [Option<usize>],
    width: usize,
    height: usize,
    row: usize,
    palette_colors: usize,
}

pub(crate) fn prepare(
    data: &[u8],
    bounds: crate::TerminalImageBounds,
    profile: &crate::TerminalImageLimits,
    source: crate::boundary::InspectedSource,
) -> Result<(Vec<u8>, crate::TerminalImageRows), crate::TerminalImageError> {
    debug_assert!(!data.is_empty());
    debug_assert!(bounds.max_width.get() > 0);
    let rgba = decode_resized_rgba(data, bounds, profile, source)?;
    let pixels = image_pixels(&rgba);
    let allowed_palette = usize::from(crate::boundary::limits::values(profile).max_palette_colors);
    let palette = crate::color::palette_from_rgba(&rgba, allowed_palette);
    if palette.is_empty() {
        return Err(preparation_failed());
    }
    preflight_work_and_output(pixels, palette.len(), profile)?;
    let lookup = crate::color::lookup(&palette);
    let indices: Vec<Option<usize>> = rgba
        .pixels()
        .copied()
        .map(|pixel| {
            crate::color::visible(pixel)
                .then(|| crate::color::nearest(crate::color::rgb(pixel), &palette, &lookup))
        })
        .collect();
    let bytes = build_payload(pixels, &palette, &indices, profile)?;
    let rows = rows_from_pixel_height(pixels.height)?;
    Ok((bytes, rows))
}

fn decode_resized_rgba(
    data: &[u8],
    bounds: crate::TerminalImageBounds,
    profile: &crate::TerminalImageLimits,
    source: crate::boundary::InspectedSource,
) -> Result<image::RgbaImage, crate::TerminalImageError> {
    debug_assert!(!data.is_empty());
    debug_assert!(source.width > 0);
    let target = max_pixel_bounds(bounds);
    let source_pixels = u64::from(source.width)
        .checked_mul(u64::from(source.height))
        .ok_or_else(decoded_budget)?;
    let target_pixels = u64::from(target.width)
        .checked_mul(u64::from(target.height))
        .ok_or_else(decoded_budget)?;
    crate::boundary::limits::checked_decode_reserve(
        crate::boundary::limits::DecodePixelCounts {
            source: source_pixels,
            target: target_pixels,
        },
        profile,
    )?;
    let mut reader =
        image::ImageReader::with_format(std::io::Cursor::new(data), source.image_format);
    reader.limits(crate::boundary::limits::decoder_resource_profile(profile));
    let decoded = reader.decode().map_err(|_| decode_failed())?;
    if decoded.width() != source.width || decoded.height() != source.height {
        return Err(decode_failed());
    }
    Ok(decoded
        .resize(
            target.width,
            target.height,
            image::imageops::FilterType::Triangle,
        )
        .to_rgba8())
}

fn preflight_work_and_output(
    pixels: PixelBounds,
    palette_colors: usize,
    profile: &crate::TerminalImageLimits,
) -> Result<(), crate::TerminalImageError> {
    debug_assert!(pixels.width > 0);
    debug_assert!(palette_colors > 0);
    let values = crate::boundary::limits::values(profile);
    let pixel_count = u64::from(pixels.width)
        .checked_mul(u64::from(pixels.height))
        .ok_or_else(preparation_failed)?;
    let palette_count = u64::try_from(palette_colors).map_err(|_| preparation_failed())?;
    let work_units = pixel_count
        .checked_mul(palette_count)
        .and_then(|value| value.checked_mul(2))
        .ok_or_else(preparation_failed)?;
    if work_units > values.max_work_units {
        return Err(crate::TerminalImageError::measured(
            crate::TerminalImageErrorCode::OutputBudgetExceeded,
            crate::TerminalImageLimitClass::WorkUnits,
            work_units,
            values.max_work_units,
        ));
    }
    let bands = usize::try_from(pixels.height.div_ceil(crate::SIXEL_ROW_PIXEL_HEIGHT))
        .map_err(|_| preparation_failed())?;
    let width = usize::try_from(pixels.width).map_err(|_| preparation_failed())?;
    let width_with_frame = width.checked_add(16).ok_or_else(output_budget)?;
    let palette_frame = palette_colors.checked_mul(32).ok_or_else(output_budget)?;
    let worst = bands
        .checked_mul(palette_colors)
        .and_then(|value| value.checked_mul(width_with_frame))
        .and_then(|value| value.checked_add(palette_frame))
        .and_then(|value| value.checked_add(64))
        .ok_or_else(output_budget)?;
    crate::boundary::limits::check_output(worst, profile)
}

fn build_payload(
    pixels: PixelBounds,
    palette: &[[u8; crate::RGB_CHANNEL_COUNT]],
    indices: &[Option<usize>],
    profile: &crate::TerminalImageLimits,
) -> Result<Vec<u8>, crate::TerminalImageError> {
    debug_assert!(!palette.is_empty());
    debug_assert_eq!(
        u64::try_from(indices.len()).ok(),
        u64::from(pixels.width).checked_mul(u64::from(pixels.height))
    );
    let mut output = StagedText::new();
    output.format(
        profile,
        format_args!("\x1bP0;1;0q\"1;1;{};{}", pixels.width, pixels.height),
    )?;
    for (index, color) in palette.iter().enumerate() {
        output.format(
            profile,
            format_args!(
                "#{index};2;{};{};{}",
                crate::color::channel_percent(color[0]),
                crate::color::channel_percent(color[1]),
                crate::color::channel_percent(color[2])
            ),
        )?;
    }
    let width = usize::try_from(pixels.width).map_err(|_| preparation_failed())?;
    let height = usize::try_from(pixels.height).map_err(|_| preparation_failed())?;
    for row in (0..height).step_by(crate::SIXEL_ROW_STEP) {
        let used = band_colors(BandRequest {
            indices,
            width,
            height,
            row,
            palette_colors: palette.len(),
        });
        for (pass, color) in used.iter().copied().enumerate() {
            output.format(profile, format_args!("#{color}"))?;
            for column in 0..width {
                let mut bits = 0u8;
                for delta in 0..crate::SIXEL_ROW_STEP {
                    let y = row.saturating_add(delta);
                    let pixel_index = y.saturating_mul(width).saturating_add(column);
                    if y < height && indices.get(pixel_index) == Some(&Some(color)) {
                        let delta_y = u32::try_from(delta).map_err(|_| preparation_failed())?;
                        bits |= bit(delta_y);
                    }
                }
                output.character(
                    profile,
                    char::from(crate::SIXEL_CHAR_OFFSET.saturating_add(bits)),
                )?;
            }
            if pass.saturating_add(1) < used.len() {
                output.character(profile, '$')?;
            }
        }
        output.character(profile, '-')?;
    }
    output.text(profile, "\x1b\\\n")?;
    Ok(output.finish().into_bytes())
}

fn band_colors(request: BandRequest<'_>) -> Vec<usize> {
    let mut used = vec![false; request.palette_colors];
    for y in request.row
        ..request
            .row
            .saturating_add(crate::SIXEL_ROW_STEP)
            .min(request.height)
    {
        let start = y.saturating_mul(request.width);
        let end = y.saturating_add(1).saturating_mul(request.width);
        for index in request.indices[start..end].iter().flatten() {
            used[*index] = true;
        }
    }
    used.into_iter()
        .enumerate()
        .filter_map(|(index, present)| present.then_some(index))
        .collect()
}

struct StagedText(String);
impl StagedText {
    const fn new() -> Self {
        Self(String::new())
    }
    fn format(
        &mut self,
        profile: &crate::TerminalImageLimits,
        arguments: std::fmt::Arguments<'_>,
    ) -> Result<(), crate::TerminalImageError> {
        self.0
            .write_fmt(arguments)
            .map_err(|_| preparation_failed())?;
        crate::boundary::limits::check_output(self.0.len(), profile)
    }
    fn text(
        &mut self,
        profile: &crate::TerminalImageLimits,
        value: &str,
    ) -> Result<(), crate::TerminalImageError> {
        self.0.push_str(value);
        crate::boundary::limits::check_output(self.0.len(), profile)
    }
    fn character(
        &mut self,
        profile: &crate::TerminalImageLimits,
        value: char,
    ) -> Result<(), crate::TerminalImageError> {
        self.0.push(value);
        crate::boundary::limits::check_output(self.0.len(), profile)
    }
    fn finish(self) -> String {
        self.0
    }
}
fn max_pixel_bounds(bounds: crate::TerminalImageBounds) -> PixelBounds {
    PixelBounds {
        width: u32::from(bounds.max_width.get()).saturating_mul(crate::SIXEL_CELL_WIDTH_PIXELS),
        height: u32::from(bounds.max_height.get()).saturating_mul(crate::SIXEL_CELL_HEIGHT_PIXELS),
    }
}
fn image_pixels(rgba: &image::RgbaImage) -> PixelBounds {
    let (width, height) = rgba.dimensions();
    PixelBounds { width, height }
}
pub(crate) fn bit(delta_y: u32) -> u8 {
    match delta_y {
        0 => crate::SIXEL_BIT_ZERO,
        1 => crate::SIXEL_BIT_ONE,
        2 => crate::SIXEL_BIT_TWO,
        3 => crate::SIXEL_BIT_THREE,
        4 => crate::SIXEL_BIT_FOUR,
        5 => crate::SIXEL_BIT_FIVE,
        _ => 0,
    }
}
fn rows_from_pixel_height(
    height: u32,
) -> Result<crate::TerminalImageRows, crate::TerminalImageError> {
    let rows = height.div_ceil(crate::SIXEL_CELL_HEIGHT_PIXELS);
    let rows_u16 = u16::try_from(rows).map_err(|_| preparation_failed())?;
    Ok(crate::TerminalImageRows::new(rows_u16))
}
const fn output_budget() -> crate::TerminalImageError {
    crate::TerminalImageError::plain(crate::TerminalImageErrorCode::OutputBudgetExceeded)
}
const fn decoded_budget() -> crate::TerminalImageError {
    crate::TerminalImageError::plain(crate::TerminalImageErrorCode::DecodedBudgetExceeded)
}
const fn decode_failed() -> crate::TerminalImageError {
    crate::TerminalImageError::plain(crate::TerminalImageErrorCode::DecodeFailed)
}
const fn preparation_failed() -> crate::TerminalImageError {
    crate::TerminalImageError::plain(crate::TerminalImageErrorCode::PreparationFailed)
}
