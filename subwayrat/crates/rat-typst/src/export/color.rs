const DEFAULT_TEXT_RED: u8 = 220;
const DEFAULT_TEXT_GREEN: u8 = 220;
const DEFAULT_TEXT_BLUE: u8 = 220;
const BLACK_COMPONENT: u8 = 0;
const DARK_COMPONENT: u8 = 128;
const ANSI_YELLOW_GREEN_COMPONENT: u8 = 128;
const ANSI_GRAY_COMPONENT: u8 = 192;
const BRIGHT_COMPONENT: u8 = 255;
const ANSI_DARK_GRAY_COMPONENT: u8 = 128;
const ANSI_256_TABLE_LEN: usize = 16;
const ANSI_256_CUBE_START: u8 = 16;
const ANSI_256_CUBE_END: u8 = 231;
const ANSI_256_GRAYSCALE_START: u8 = 232;
const ANSI_256_CUBE_CHANNEL_COUNT: usize = 6;
const ANSI_256_CUBE_RED_DIVISOR: u8 = 36;
const ANSI_256_CUBE_GREEN_DIVISOR: u8 = 6;
const ANSI_256_LEVEL_0: u8 = 0;
const ANSI_256_LEVEL_1: u8 = 95;
const ANSI_256_LEVEL_2: u8 = 135;
const ANSI_256_LEVEL_3: u8 = 175;
const ANSI_256_LEVEL_4: u8 = 215;
const ANSI_256_LEVEL_5: u8 = 255;
const ANSI_256_GRAYSCALE_BASE: u8 = 8;
const ANSI_256_GRAYSCALE_STEP: u8 = 10;
const LUMA_RED_WEIGHT: u32 = 299;
const LUMA_GREEN_WEIGHT: u32 = 587;
const LUMA_BLUE_WEIGHT: u32 = 114;
const LUMA_WEIGHT_TOTAL: u32 = 1_000;
const LUMA_LIGHT_THRESHOLD: u32 = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Rgb {
    pub(super) red: u8,
    pub(super) green: u8,
    pub(super) blue: u8,
}

impl Rgb {
    const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }
}

pub(super) const DEFAULT_TEXT_RGB: Rgb =
    Rgb::new(DEFAULT_TEXT_RED, DEFAULT_TEXT_GREEN, DEFAULT_TEXT_BLUE);
const ANSI_256_CUBE_LEVELS: [u8; ANSI_256_CUBE_CHANNEL_COUNT] = [
    ANSI_256_LEVEL_0,
    ANSI_256_LEVEL_1,
    ANSI_256_LEVEL_2,
    ANSI_256_LEVEL_3,
    ANSI_256_LEVEL_4,
    ANSI_256_LEVEL_5,
];
const ANSI_256_STANDARD: [Rgb; ANSI_256_TABLE_LEN] = [
    Rgb::new(BLACK_COMPONENT, BLACK_COMPONENT, BLACK_COMPONENT),
    Rgb::new(DARK_COMPONENT, BLACK_COMPONENT, BLACK_COMPONENT),
    Rgb::new(
        BLACK_COMPONENT,
        ANSI_YELLOW_GREEN_COMPONENT,
        BLACK_COMPONENT,
    ),
    Rgb::new(
        ANSI_YELLOW_GREEN_COMPONENT,
        ANSI_YELLOW_GREEN_COMPONENT,
        BLACK_COMPONENT,
    ),
    Rgb::new(BLACK_COMPONENT, BLACK_COMPONENT, DARK_COMPONENT),
    Rgb::new(DARK_COMPONENT, BLACK_COMPONENT, DARK_COMPONENT),
    Rgb::new(
        BLACK_COMPONENT,
        ANSI_YELLOW_GREEN_COMPONENT,
        ANSI_YELLOW_GREEN_COMPONENT,
    ),
    Rgb::new(
        ANSI_GRAY_COMPONENT,
        ANSI_GRAY_COMPONENT,
        ANSI_GRAY_COMPONENT,
    ),
    Rgb::new(
        ANSI_DARK_GRAY_COMPONENT,
        ANSI_DARK_GRAY_COMPONENT,
        ANSI_DARK_GRAY_COMPONENT,
    ),
    Rgb::new(BRIGHT_COMPONENT, BLACK_COMPONENT, BLACK_COMPONENT),
    Rgb::new(BLACK_COMPONENT, BRIGHT_COMPONENT, BLACK_COMPONENT),
    Rgb::new(BRIGHT_COMPONENT, BRIGHT_COMPONENT, BLACK_COMPONENT),
    Rgb::new(BLACK_COMPONENT, BLACK_COMPONENT, BRIGHT_COMPONENT),
    Rgb::new(BRIGHT_COMPONENT, BLACK_COMPONENT, BRIGHT_COMPONENT),
    Rgb::new(BLACK_COMPONENT, BRIGHT_COMPONENT, BRIGHT_COMPONENT),
    Rgb::new(BRIGHT_COMPONENT, BRIGHT_COMPONENT, BRIGHT_COMPONENT),
];

pub(super) fn resolve_or_default(
    value: ratatui::style::Color,
    default: ratatui::style::Color,
) -> Option<Rgb> {
    match value {
        ratatui::style::Color::Reset => to_rgb(default),
        _ => to_rgb(value),
    }
}

pub(super) fn format_rgb(value: Rgb) -> String {
    format!(
        "rgb(\"#{:02x}{:02x}{:02x}\")",
        value.red, value.green, value.blue
    )
}

fn to_rgb(value: ratatui::style::Color) -> Option<Rgb> {
    match value {
        ratatui::style::Color::Reset => None,
        ratatui::style::Color::Black => Some(ANSI_256_STANDARD[0]),
        ratatui::style::Color::Red => Some(ANSI_256_STANDARD[1]),
        ratatui::style::Color::Green => Some(ANSI_256_STANDARD[2]),
        ratatui::style::Color::Yellow => Some(ANSI_256_STANDARD[3]),
        ratatui::style::Color::Blue => Some(ANSI_256_STANDARD[4]),
        ratatui::style::Color::Magenta => Some(ANSI_256_STANDARD[5]),
        ratatui::style::Color::Cyan => Some(ANSI_256_STANDARD[6]),
        ratatui::style::Color::Gray => Some(ANSI_256_STANDARD[7]),
        ratatui::style::Color::DarkGray => Some(ANSI_256_STANDARD[8]),
        ratatui::style::Color::LightRed => Some(ANSI_256_STANDARD[9]),
        ratatui::style::Color::LightGreen => Some(ANSI_256_STANDARD[10]),
        ratatui::style::Color::LightYellow => Some(ANSI_256_STANDARD[11]),
        ratatui::style::Color::LightBlue => Some(ANSI_256_STANDARD[12]),
        ratatui::style::Color::LightMagenta => Some(ANSI_256_STANDARD[13]),
        ratatui::style::Color::LightCyan => Some(ANSI_256_STANDARD[14]),
        ratatui::style::Color::White => Some(ANSI_256_STANDARD[15]),
        ratatui::style::Color::Rgb(red, green, blue) => Some(Rgb::new(red, green, blue)),
        ratatui::style::Color::Indexed(index) => Some(indexed_to_rgb(index)),
    }
}

fn indexed_to_rgb(index: u8) -> Rgb {
    debug_assert_eq!(ANSI_256_STANDARD.len(), ANSI_256_TABLE_LEN);
    debug_assert_eq!(ANSI_256_CUBE_LEVELS.len(), ANSI_256_CUBE_CHANNEL_COUNT);
    debug_assert!(ANSI_256_CUBE_END >= ANSI_256_CUBE_START);
    debug_assert!(ANSI_256_GRAYSCALE_START > ANSI_256_CUBE_END);

    if usize::from(index) < ANSI_256_TABLE_LEN {
        return ANSI_256_STANDARD[usize::from(index)];
    }

    if index <= ANSI_256_CUBE_END {
        let cube_index = index.saturating_sub(ANSI_256_CUBE_START);
        let red_index = usize::from(cube_index / ANSI_256_CUBE_RED_DIVISOR);
        let green_index =
            usize::from((cube_index % ANSI_256_CUBE_RED_DIVISOR) / ANSI_256_CUBE_GREEN_DIVISOR);
        let blue_index = usize::from(cube_index % ANSI_256_CUBE_GREEN_DIVISOR);
        debug_assert!(red_index < ANSI_256_CUBE_LEVELS.len());
        debug_assert!(green_index < ANSI_256_CUBE_LEVELS.len());
        debug_assert!(blue_index < ANSI_256_CUBE_LEVELS.len());
        return Rgb::new(
            ANSI_256_CUBE_LEVELS[red_index],
            ANSI_256_CUBE_LEVELS[green_index],
            ANSI_256_CUBE_LEVELS[blue_index],
        );
    }

    let grayscale_slot = index.saturating_sub(ANSI_256_GRAYSCALE_START);
    let gray_value = u16::from(ANSI_256_GRAYSCALE_BASE).saturating_add(
        u16::from(grayscale_slot).saturating_mul(u16::from(ANSI_256_GRAYSCALE_STEP)),
    );
    let gray = match u8::try_from(gray_value) {
        Ok(value) => value,
        Err(_) => ANSI_256_LEVEL_5,
    };
    Rgb::new(gray, gray, gray)
}

/// Black or white, whichever reads better on `fill`.
///
/// Reverse video of a cell with no background colour has nothing to swap the
/// foreground into; the glyph needs a colour that contrasts with its new fill.
pub(super) fn contrasting_text(fill: Rgb) -> Rgb {
    let luma = (LUMA_RED_WEIGHT * u32::from(fill.red)
        + LUMA_GREEN_WEIGHT * u32::from(fill.green)
        + LUMA_BLUE_WEIGHT * u32::from(fill.blue))
        / LUMA_WEIGHT_TOTAL;
    if luma >= LUMA_LIGHT_THRESHOLD {
        Rgb::new(BLACK_COMPONENT, BLACK_COMPONENT, BLACK_COMPONENT)
    } else {
        Rgb::new(BRIGHT_COMPONENT, BRIGHT_COMPONENT, BRIGHT_COMPONENT)
    }
}
