pub(crate) fn palette_from_rgba(
    rgba: &image::RgbaImage,
    max_colors: usize,
) -> Vec<[u8; crate::RGB_CHANNEL_COUNT]> {
    let mut frequency = std::collections::HashMap::new();
    for pixel in rgba.pixels().copied() {
        if visible(pixel) {
            let key = quantized(rgb(pixel));
            let counter = frequency.entry(key).or_insert(0usize);
            *counter = counter.saturating_add(usize::from(crate::PLACEHOLDER_ROW_COUNT));
        }
    }
    most_frequent(frequency, max_colors)
}

#[cfg(test)]
pub(crate) fn palette_for_pixels(
    pixels: &[[u8; crate::RGB_CHANNEL_COUNT]],
    max_colors: usize,
) -> Vec<[u8; crate::RGB_CHANNEL_COUNT]> {
    let mut frequency = std::collections::HashMap::with_capacity(pixels.len());
    for pixel in pixels {
        let key = quantized(*pixel);
        let counter = frequency.entry(key).or_insert(0usize);
        *counter = counter.saturating_add(usize::from(crate::PLACEHOLDER_ROW_COUNT));
    }
    most_frequent(frequency, max_colors)
}

fn most_frequent(
    frequency: std::collections::HashMap<[u8; crate::RGB_CHANNEL_COUNT], usize>,
    max_colors: usize,
) -> Vec<[u8; crate::RGB_CHANNEL_COUNT]> {
    let mut sorted: Vec<_> = frequency.into_iter().collect();
    sorted.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    sorted.truncate(max_colors);
    sorted.into_iter().map(|(color, _)| color).collect()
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

pub(crate) fn channel_percent(channel: u8) -> u32 {
    u32::from(channel).saturating_mul(crate::SIXEL_COLOR_PERCENT_MAX) / crate::COLOR_CHANNEL_MAX
}
