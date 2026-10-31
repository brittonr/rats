pub(crate) fn palette_from_rgba(
    rgba: &image::RgbaImage,
    max_colors: usize,
) -> Vec<[u8; crate::RGB_CHANNEL_COUNT]> {
    debug_assert!(max_colors > 0);
    debug_assert_eq!(crate::QUANTIZED_COLOR_COUNT, 32_768);
    let mut frequency = vec![0usize; crate::QUANTIZED_COLOR_COUNT];
    for pixel in rgba.pixels().copied() {
        if visible(pixel) {
            let index = quantized_index(rgb(pixel));
            frequency[index] = frequency[index].saturating_add(1);
        }
    }
    let mut present: Vec<_> = frequency
        .into_iter()
        .enumerate()
        .filter(|(_, count)| *count != 0)
        .collect();
    present.sort_by(|(left_index, left_count), (right_index, right_count)| {
        right_count
            .cmp(left_count)
            .then_with(|| left_index.cmp(right_index))
    });
    present.truncate(max_colors);
    present
        .into_iter()
        .filter_map(|(index, _)| from_quantized_index(index))
        .collect()
}

pub(crate) fn lookup(
    palette: &[[u8; crate::RGB_CHANNEL_COUNT]],
) -> std::collections::HashMap<[u8; crate::RGB_CHANNEL_COUNT], usize> {
    let mut map = std::collections::HashMap::with_capacity(palette.len());
    for (index, color) in palette.iter().copied().enumerate() {
        map.insert(color, index);
    }
    debug_assert!(map.len() <= palette.len());
    map
}

pub(crate) fn nearest(
    rgb: [u8; crate::RGB_CHANNEL_COUNT],
    palette: &[[u8; crate::RGB_CHANNEL_COUNT]],
    lookup: &std::collections::HashMap<[u8; crate::RGB_CHANNEL_COUNT], usize>,
) -> usize {
    debug_assert!(!palette.is_empty());
    let key = quantized(rgb);
    if let Some(index) = lookup.get(&key) {
        return *index;
    }
    nearest_by_distance(rgb, palette)
}

fn nearest_by_distance(
    rgb: [u8; crate::RGB_CHANNEL_COUNT],
    palette: &[[u8; crate::RGB_CHANNEL_COUNT]],
) -> usize {
    let mut best_index = 0usize;
    let mut best_distance = u32::MAX;
    for (index, color) in palette.iter().copied().enumerate() {
        let distance = distance_squared(rgb, color);
        if distance < best_distance {
            best_distance = distance;
            best_index = index;
        }
    }
    debug_assert!(best_index < palette.len());
    best_index
}

fn distance_squared(
    left: [u8; crate::RGB_CHANNEL_COUNT],
    right: [u8; crate::RGB_CHANNEL_COUNT],
) -> u32 {
    let red_delta = i32::from(left[0]) - i32::from(right[0]);
    let green_delta = i32::from(left[1]) - i32::from(right[1]);
    let blue_delta = i32::from(left[2]) - i32::from(right[2]);
    let red = red_delta.unsigned_abs();
    let green = green_delta.unsigned_abs();
    let blue = blue_delta.unsigned_abs();
    red.saturating_mul(red)
        .saturating_add(green.saturating_mul(green))
        .saturating_add(blue.saturating_mul(blue))
}

pub(crate) fn visible(pixel: image::Rgba<u8>) -> bool {
    pixel.0[crate::RGB_CHANNEL_COUNT] > crate::SIXEL_ALPHA_THRESHOLD
}

pub(crate) fn rgb(pixel: image::Rgba<u8>) -> [u8; crate::RGB_CHANNEL_COUNT] {
    [pixel.0[0], pixel.0[1], pixel.0[2]]
}

fn quantized(rgb: [u8; crate::RGB_CHANNEL_COUNT]) -> [u8; crate::RGB_CHANNEL_COUNT] {
    [
        rgb[0] & crate::QUANTIZATION_MASK,
        rgb[1] & crate::QUANTIZATION_MASK,
        rgb[2] & crate::QUANTIZATION_MASK,
    ]
}

fn quantized_index(rgb: [u8; crate::RGB_CHANNEL_COUNT]) -> usize {
    let quantized = quantized(rgb);
    let red = usize::from(quantized[0] >> crate::QUANTIZATION_SHIFT);
    let green = usize::from(quantized[1] >> crate::QUANTIZATION_SHIFT);
    let blue = usize::from(quantized[2] >> crate::QUANTIZATION_SHIFT);
    red.saturating_mul(crate::QUANTIZED_CHANNEL_LEVELS)
        .saturating_add(green)
        .saturating_mul(crate::QUANTIZED_CHANNEL_LEVELS)
        .saturating_add(blue)
}

fn from_quantized_index(index: usize) -> Option<[u8; crate::RGB_CHANNEL_COUNT]> {
    let red = index.checked_div(1_024)?;
    let remainder = index % 1_024;
    let green = remainder.checked_div(32)?;
    let blue = remainder % 32;
    Some([
        u8::try_from(red << crate::QUANTIZATION_SHIFT).ok()?,
        u8::try_from(green << crate::QUANTIZATION_SHIFT).ok()?,
        u8::try_from(blue << crate::QUANTIZATION_SHIFT).ok()?,
    ])
}

/// Sixel intensity percent of one channel of a quantized palette color.
///
/// Palette channels keep only their top five bits, so the brightest bucket
/// would top out at 248/255 (97%). Repeating the kept high bits into the
/// dropped low bits lets that bucket reach 100% while zero stays zero.
pub(crate) fn channel_percent(channel: u8) -> u32 {
    let expanded = channel | (channel >> crate::QUANTIZATION_EXPAND_SHIFT);
    u32::from(expanded).saturating_mul(crate::SIXEL_COLOR_PERCENT_MAX) / crate::COLOR_CHANNEL_MAX
}
