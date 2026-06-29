const TEST_WIDTH: crate::TerminalCellWidth = crate::TerminalCellWidth::new(80);
const TEST_HEIGHT: crate::TerminalCellHeight = crate::TerminalCellHeight::new(24);
const SMALL_IMAGE_WIDTH: crate::TerminalCellWidth = crate::TerminalCellWidth::new(40);
const SMALL_IMAGE_HEIGHT: crate::TerminalCellHeight = crate::TerminalCellHeight::new(10);
const ITERM_TEST_HEIGHT: crate::TerminalCellHeight = crate::TerminalCellHeight::new(20);
const PLACEHOLDER_BYTES: usize = 500;
const PLACEHOLDER_KIB_BYTES: usize = 2_048;
const RED_PNG_WIDTH: u32 = 2;
const RED_PNG_HEIGHT: u32 = 2;
const PALETTE_LIMIT: usize = 10;
const LARGE_KITTY_BYTES: usize = 4_000;
const RED_CHANNEL_MAX: u8 = 255;
const OPAQUE_ALPHA: u8 = 255;
const UNKNOWN_TERM_PROGRAM: &str = "unknown";

#[test]
fn detect_protocol_from_empty_environment_returns_none() {
    let environment = crate::ProtocolEnvironment::test_only(None, false, false, None);

    let protocol = crate::detect_protocol_from_environment(&environment);

    assert_eq!(protocol, crate::ImageProtocol::None);
}

#[test]
fn detect_protocol_from_terminal_program_prefers_specific_program() {
    let environment = crate::ProtocolEnvironment::test_only(
        Some("iTerm.app".to_string()),
        true,
        true,
        Some("mlterm".to_string()),
    );

    let protocol = crate::detect_protocol_from_environment(&environment);

    assert_eq!(protocol, crate::ImageProtocol::Iterm2);
}

#[test]
fn detect_protocol_from_sixel_override_accepts_missing_term_program() {
    let environment = crate::ProtocolEnvironment::test_only(None, false, true, None);

    let protocol = crate::detect_protocol_from_environment(&environment);

    assert_eq!(protocol, crate::ImageProtocol::Sixel);
}

#[test]
fn detect_protocol_from_unknown_terminal_program_checks_kitty_window() {
    let environment = crate::ProtocolEnvironment::test_only(
        Some(UNKNOWN_TERM_PROGRAM.to_string()),
        true,
        false,
        None,
    );

    let protocol = crate::detect_protocol_from_environment(&environment);

    assert_eq!(protocol, crate::ImageProtocol::Kitty);
}

#[test]
fn render_empty_data_returns_none() {
    let result = crate::render_image_to_terminal(render_request(&[], crate::ImageProtocol::None));

    assert_eq!(result, None);
}

#[test]
fn render_placeholder_bytes_returns_one_row() {
    let data = vec![0u8; PLACEHOLDER_BYTES];
    let result = crate::placeholder::render(&data);

    assert!(result.is_ok());
    assert_eq!(rows_or_zero(result), crate::PLACEHOLDER_ROW_COUNT);
}

#[test]
fn render_placeholder_kib_returns_one_row() {
    let data = vec![0u8; PLACEHOLDER_KIB_BYTES];
    let result = crate::placeholder::render(&data);

    assert!(result.is_ok());
    assert_eq!(rows_or_zero(result), crate::PLACEHOLDER_ROW_COUNT);
}

#[test]
fn render_placeholder_mib_returns_one_row() {
    let data =
        vec![0u8; crate::BYTES_PER_MIB.saturating_add(usize::from(crate::PLACEHOLDER_ROW_COUNT))];
    let result = crate::placeholder::render(&data);

    assert!(result.is_ok());
    assert_eq!(rows_or_zero(result), crate::PLACEHOLDER_ROW_COUNT);
}

#[test]
fn render_none_protocol_uses_placeholder() {
    let result =
        crate::render_image_to_terminal(render_request(&[1, 2, 3], crate::ImageProtocol::None));

    assert_eq!(
        result.map(crate::TerminalImageRows::get),
        Some(crate::PLACEHOLDER_ROW_COUNT)
    );
}

#[test]
fn render_sixel_invalid_data_falls_back() {
    let result =
        crate::render_image_to_terminal(render_request(&[1, 2, 3], crate::ImageProtocol::Sixel));

    assert_eq!(
        result.map(crate::TerminalImageRows::get),
        Some(crate::PLACEHOLDER_ROW_COUNT)
    );
}

#[test]
fn render_sixel_valid_png_returns_rows() {
    let bytes = red_png_bytes();
    let result = crate::sixel::render(&bytes, small_bounds());

    assert!(result.is_ok());
    assert!(rows_or_zero(result) >= crate::PLACEHOLDER_ROW_COUNT);
}

#[test]
fn build_palette_limits_colors() {
    let pixels: Vec<[u8; crate::RGB_CHANNEL_COUNT]> =
        (0..=RED_CHANNEL_MAX).map(|red| [red, 0, 0]).collect();
    let palette = crate::color::palette_for_pixels(&pixels, PALETTE_LIMIT);

    assert!(palette.len() <= PALETTE_LIMIT);
}

#[test]
fn build_palette_empty_input_returns_empty_palette() {
    let palette = crate::color::palette_for_pixels(&[], PALETTE_LIMIT);

    assert!(palette.is_empty());
}

#[test]
fn nearest_color_exact_match_uses_quantized_lookup() {
    let palette = vec![[0, 0, 0], [248, 0, 0], [0, 248, 0]];
    let lookup = crate::color::lookup(&palette);

    let color_index = crate::color::nearest([RED_CHANNEL_MAX, 0, 0], &palette, &lookup);

    assert_eq!(color_index, usize::from(crate::PLACEHOLDER_ROW_COUNT));
}

#[test]
fn nearest_color_distance_fallback_picks_closest_palette_entry() {
    let palette = vec![[0, 0, 0], [200, 0, 0]];
    let lookup = crate::color::lookup(&palette);

    let color_index = crate::color::nearest([180, 0, 0], &palette, &lookup);

    assert_eq!(color_index, usize::from(crate::PLACEHOLDER_ROW_COUNT));
}

#[test]
fn kitty_render_small_image_returns_requested_height() {
    let data = b"fake png data for testing";
    let result = crate::kitty::render(data, small_bounds());

    assert!(result.is_ok());
    assert_eq!(rows_or_zero(result), SMALL_IMAGE_HEIGHT.get());
}

#[test]
fn kitty_render_chunked_returns_requested_height() {
    let data = vec![0xABu8; LARGE_KITTY_BYTES];
    let result = crate::kitty::render(&data, default_bounds());

    assert!(result.is_ok());
    assert_eq!(rows_or_zero(result), TEST_HEIGHT.get());
}

#[test]
fn iterm2_render_returns_estimated_rows() {
    let data = b"fake image bytes";
    let result = crate::kitty::render_iterm2(
        data,
        crate::TerminalImageBounds::new(SMALL_IMAGE_WIDTH, ITERM_TEST_HEIGHT),
    );

    assert!(result.is_ok());
    assert_eq!(rows_or_zero(result), crate::ITERM_MAX_ESTIMATED_ROWS);
}

#[test]
fn protocol_equality_distinguishes_variants() {
    assert_eq!(crate::ImageProtocol::Kitty, crate::ImageProtocol::Kitty);
    assert_ne!(crate::ImageProtocol::Kitty, crate::ImageProtocol::Iterm2);
    assert_ne!(crate::ImageProtocol::None, crate::ImageProtocol::Sixel);
}

#[test]
fn sixel_bit_rejects_out_of_band_offsets() {
    let bit = crate::sixel::bit(crate::SIXEL_ROW_PIXEL_HEIGHT);

    assert_eq!(bit, 0);
}

fn render_request(
    data: &[u8],
    protocol: crate::ImageProtocol,
) -> crate::TerminalImageRenderRequest<'_> {
    crate::TerminalImageRenderRequest {
        data,
        protocol,
        bounds: default_bounds(),
    }
}

fn default_bounds() -> crate::TerminalImageBounds {
    crate::TerminalImageBounds::new(TEST_WIDTH, TEST_HEIGHT)
}

fn small_bounds() -> crate::TerminalImageBounds {
    crate::TerminalImageBounds::new(SMALL_IMAGE_WIDTH, SMALL_IMAGE_HEIGHT)
}

fn rows_or_zero(result: std::io::Result<crate::TerminalImageRows>) -> u16 {
    match result {
        Ok(rows) => rows.get(),
        Err(_) => 0,
    }
}

fn red_png_bytes() -> Vec<u8> {
    let mut image = image::RgbaImage::new(RED_PNG_WIDTH, RED_PNG_HEIGHT);
    for pixel in image.pixels_mut() {
        *pixel = image::Rgba([RED_CHANNEL_MAX, 0, 0, OPAQUE_ALPHA]);
    }

    let mut bytes = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut bytes);
    let result = image.write_to(&mut cursor, image::ImageFormat::Png);
    assert!(result.is_ok());
    bytes
}
