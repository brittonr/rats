use std::io::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PixelBounds {
    width: u32,
    height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Row(u32);

#[derive(Debug, Clone, Copy)]
struct Context<'a> {
    rgba: &'a image::RgbaImage,
    palette: &'a [[u8; crate::RGB_CHANNEL_COUNT]],
    lookup: &'a std::collections::HashMap<[u8; crate::RGB_CHANNEL_COUNT], usize>,
    pixels: PixelBounds,
}

#[derive(Debug, Clone, Copy)]
struct ColumnRequest<'a> {
    context: Context<'a>,
    column: u32,
    row: Row,
    color_index: usize,
}

#[derive(Debug, Clone)]
struct Payload {
    inner: String,
}

impl Payload {
    fn new() -> Self {
        Self {
            inner: String::new(),
        }
    }

    fn append_header(&mut self, pixels: PixelBounds) {
        debug_assert!(pixels.width > 0);
        debug_assert!(pixels.height > 0);
        self.inner.push_str("\x1bP0;1;0q");
        self.inner
            .push_str(&format!("\"1;1;{};{}", pixels.width, pixels.height));
    }

    fn append_palette(&mut self, palette: &[[u8; crate::RGB_CHANNEL_COUNT]]) {
        debug_assert!(!palette.is_empty());
        for (index, color) in palette.iter().enumerate() {
            let red_percent = crate::color::channel_percent(color[0]);
            let green_percent = crate::color::channel_percent(color[1]);
            let blue_percent = crate::color::channel_percent(color[2]);
            self.inner.push_str(&format!(
                "#{index};2;{red_percent};{green_percent};{blue_percent}"
            ));
        }
    }

    fn append_rows(&mut self, context: Context<'_>) {
        debug_assert!(context.pixels.height > 0);
        for row in (0..context.pixels.height).step_by(crate::SIXEL_ROW_STEP) {
            self.append_band(context, Row(row));
            self.inner.push('-');
        }
    }

    fn append_band(&mut self, context: Context<'_>, row: Row) {
        let colors_used = collect_band_colors(context, row);
        for (color_pass, color_index) in colors_used.iter().copied().enumerate() {
            self.inner.push_str(&format!("#{color_index}"));
            self.append_columns(context, row, color_index);
            if color_pass.saturating_add(usize::from(crate::PLACEHOLDER_ROW_COUNT))
                < colors_used.len()
            {
                self.inner.push('$');
            }
        }
    }

    fn append_columns(&mut self, context: Context<'_>, row: Row, color_index: usize) {
        for column in 0..context.pixels.width {
            let bits = column_bits(ColumnRequest {
                context,
                column,
                row,
                color_index,
            });
            self.inner
                .push(char::from(crate::SIXEL_CHAR_OFFSET.saturating_add(bits)));
        }
    }

    fn finish(mut self) -> String {
        self.inner.push_str("\x1b\\");
        self.inner
    }
}

pub(crate) fn render(
    data: &[u8],
    bounds: crate::TerminalImageBounds,
) -> std::io::Result<crate::TerminalImageRows> {
    debug_assert!(!data.is_empty());
    let rgba = decode_resized_rgba(data, bounds)?;
    let pixels = image_pixels(&rgba);
    if pixels.width == 0 || pixels.height == 0 {
        return crate::placeholder::render(data);
    }

    let palette = crate::color::palette_from_rgba(&rgba, crate::SIXEL_MAX_PALETTE_COLORS);
    if palette.is_empty() {
        return crate::placeholder::render(data);
    }

    let lookup = crate::color::lookup(&palette);
    let context = Context {
        rgba: &rgba,
        palette: &palette,
        lookup: &lookup,
        pixels,
    };
    let sixel = build_payload(context);
    write_payload(&sixel)?;
    Ok(rows_from_pixel_height(pixels.height))
}

fn decode_resized_rgba(
    data: &[u8],
    bounds: crate::TerminalImageBounds,
) -> std::io::Result<image::RgbaImage> {
    let image = image::load_from_memory(data)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    let pixel_bounds = max_pixel_bounds(bounds);
    debug_assert!(pixel_bounds.width > 0 || bounds.max_width.get() == 0);
    debug_assert!(pixel_bounds.height > 0 || bounds.max_height.get() == 0);
    Ok(image
        .resize(
            pixel_bounds.width,
            pixel_bounds.height,
            image::imageops::FilterType::Triangle,
        )
        .to_rgba8())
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

fn build_payload(context: Context<'_>) -> String {
    debug_assert!(!context.palette.is_empty());
    let mut payload = Payload::new();
    payload.append_header(context.pixels);
    payload.append_palette(context.palette);
    payload.append_rows(context);
    payload.finish()
}

fn collect_band_colors(context: Context<'_>, row: Row) -> Vec<usize> {
    let mut colors_used = Vec::with_capacity(context.palette.len());
    let row_end = row
        .0
        .saturating_add(crate::SIXEL_ROW_PIXEL_HEIGHT)
        .min(context.pixels.height);
    for y in row.0..row_end {
        for x in 0..context.pixels.width {
            let pixel = *context.rgba.get_pixel(x, y);
            if crate::color::visible(pixel) {
                let color_index = crate::color::nearest(
                    crate::color::rgb(pixel),
                    context.palette,
                    context.lookup,
                );
                if !colors_used.contains(&color_index) {
                    colors_used.push(color_index);
                }
            }
        }
    }
    colors_used.sort_unstable();
    debug_assert!(colors_used.len() <= context.palette.len());
    colors_used
}

fn column_bits(request: ColumnRequest<'_>) -> u8 {
    let mut bits = 0u8;
    for delta_y in 0..crate::SIXEL_ROW_PIXEL_HEIGHT {
        let y = request.row.0.saturating_add(delta_y);
        if y < request.context.pixels.height
            && pixel_matches_color(
                *request.context.rgba.get_pixel(request.column, y),
                request.context,
                request.color_index,
            )
        {
            bits |= bit(delta_y);
        }
    }
    bits
}

fn pixel_matches_color(pixel: image::Rgba<u8>, context: Context<'_>, color_index: usize) -> bool {
    crate::color::visible(pixel)
        && crate::color::nearest(crate::color::rgb(pixel), context.palette, context.lookup)
            == color_index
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

fn write_payload(sixel: &str) -> std::io::Result<()> {
    debug_assert!(sixel.starts_with("\x1bP"));
    let mut tty = crate::open_tty()?;
    tty.write_all(sixel.as_bytes())?;
    writeln!(tty)?;
    tty.flush()?;
    Ok(())
}

fn rows_from_pixel_height(height: u32) -> crate::TerminalImageRows {
    let rows = height.div_ceil(crate::SIXEL_CELL_HEIGHT_PIXELS);
    crate::TerminalImageRows::new(u16_from_u32_saturating(rows))
}

fn u16_from_u32_saturating(value: u32) -> u16 {
    match u16::try_from(value) {
        Ok(converted) => converted,
        Err(_) => u16::MAX,
    }
}
