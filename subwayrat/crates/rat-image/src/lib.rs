//! Renders images inline in the terminal using escape sequences specific to
//! the terminal emulator. Supported protocols:
//! - **Kitty** graphics protocol (kitty, WezTerm, Ghostty, and others)
//! - **iTerm2** inline image protocol (iTerm2, WezTerm)
//! - **Sixel** (xterm -ti 340, mlterm, foot, older terminals)
//!
//! The raw image bytes (PNG, JPEG, GIF, etc.) are base64-encoded and sent
//! via the appropriate escape sequence. The terminal decodes and displays them.

mod boundary;
mod color;
mod kitty;
mod placeholder;
mod sixel;
#[cfg(test)]
mod tests;

pub use boundary::{
    CheckedTerminalImageRequest, PreparedTerminalImage, TerminalImageEffectError,
    TerminalImageError, TerminalImageErrorCode, TerminalImageFormat, TerminalImageLimitClass,
    TerminalImageLimitInput, TerminalImageLimits, TerminalImageWriteError,
    TerminalImageWriteOutcome, prepare_terminal_image, write_prepared_terminal_image,
};

const CONTROLLING_TTY_PATH: &str = "/dev/tty";
const TERM_PROGRAM_ENV: &str = "TERM_PROGRAM";
const TERM_ENV: &str = "TERM";
const KITTY_WINDOW_ID_ENV: &str = "KITTY_WINDOW_ID";
const RAT_IMAGE_SIXEL_ENV: &str = "RAT_IMAGE_SIXEL";
const TERM_PROGRAM_I_TERM_APP: &str = "iTerm.app";
const TERM_PROGRAM_WEZTERM: &str = "WezTerm";
const TERM_PROGRAM_KITTY: &str = "kitty";
const TERM_PROGRAM_GHOSTTY: &str = "Ghostty";
const TERM_PROGRAM_FOOT: &str = "foot";
const TERM_MLTERM_FRAGMENT: &str = "mlterm";
const TERM_YAFT_FRAGMENT: &str = "yaft";
pub(crate) const KITTY_CHUNK_BYTES: usize = 4_096;
pub(crate) const KITTY_MAY_CONTINUE: u8 = 1;
pub(crate) const KITTY_FINAL_CHUNK: u8 = 0;
pub(crate) const SIXEL_CELL_WIDTH_PIXELS: u32 = 8;
pub(crate) const SIXEL_CELL_HEIGHT_PIXELS: u32 = 16;
pub(crate) const SIXEL_ROW_PIXEL_HEIGHT: u32 = 6;
pub(crate) const SIXEL_ROW_STEP: usize = 6;
pub(crate) const SIXEL_ALPHA_THRESHOLD: u8 = 128;
pub(crate) const SIXEL_COLOR_PERCENT_MAX: u32 = 100;
pub(crate) const COLOR_CHANNEL_MAX: u32 = 255;
pub(crate) const QUANTIZATION_MASK: u8 = 0xF8;
pub(crate) const QUANTIZATION_SHIFT: u32 = 3;
pub(crate) const QUANTIZED_CHANNEL_LEVELS: usize = 32;
pub(crate) const QUANTIZED_COLOR_COUNT: usize = 32_768;
pub(crate) const SIXEL_CHAR_OFFSET: u8 = b'?';
pub(crate) const SIXEL_BIT_ZERO: u8 = 1;
pub(crate) const SIXEL_BIT_ONE: u8 = 2;
pub(crate) const SIXEL_BIT_TWO: u8 = 4;
pub(crate) const SIXEL_BIT_THREE: u8 = 8;
pub(crate) const SIXEL_BIT_FOUR: u8 = 16;
pub(crate) const SIXEL_BIT_FIVE: u8 = 32;
pub(crate) const ITERM_MAX_ESTIMATED_ROWS: u16 = 20;
pub(crate) const PLACEHOLDER_ROW_COUNT: u16 = 1;
pub(crate) const BYTES_PER_KIB: usize = 1_024;
pub(crate) const BYTES_PER_MIB: usize = 1_048_576;
pub(crate) const DISPLAY_UNIT_TENTHS: usize = 10;
pub(crate) const RGB_CHANNEL_COUNT: usize = 3;

/// Detected terminal image protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageProtocol {
    /// Kitty graphics protocol — uses APC sequences.
    Kitty,
    /// iTerm2 inline image protocol — uses OSC 1337.
    Iterm2,
    /// Sixel protocol.
    Sixel,
    /// No image protocol detected.
    None,
}

/// Maximum image width measured in terminal cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TerminalCellWidth(u16);

impl TerminalCellWidth {
    /// Creates a terminal-cell width.
    #[must_use]
    pub const fn new(columns: u16) -> Self {
        Self(columns)
    }

    /// Returns the width in cells.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

/// Maximum image height measured in terminal cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TerminalCellHeight(u16);

impl TerminalCellHeight {
    /// Creates a terminal-cell height.
    #[must_use]
    pub const fn new(rows: u16) -> Self {
        Self(rows)
    }

    /// Returns the height in cells.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

/// Maximum terminal-cell area available to an image renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalImageBounds {
    /// Maximum width in terminal cells.
    pub max_width: TerminalCellWidth,
    /// Maximum height in terminal cells.
    pub max_height: TerminalCellHeight,
}

impl TerminalImageBounds {
    /// Creates terminal-cell bounds for image rendering.
    #[must_use]
    pub const fn new(max_width: TerminalCellWidth, max_height: TerminalCellHeight) -> Self {
        Self {
            max_width,
            max_height,
        }
    }
}

/// Number of terminal rows occupied by a rendered image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TerminalImageRows(u16);

impl TerminalImageRows {
    /// Creates a row count.
    #[must_use]
    pub const fn new(rows: u16) -> Self {
        Self(rows)
    }

    /// Returns the row count.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

/// Request data for writing one image to the terminal.
#[derive(Debug, Clone, Copy)]
pub struct TerminalImageRenderRequest<'a> {
    /// Raw image bytes (PNG, JPEG, GIF, etc.).
    pub data: &'a [u8],
    /// Terminal protocol used to render the image.
    pub protocol: ImageProtocol,
    /// Maximum terminal-cell dimensions to occupy.
    pub bounds: TerminalImageBounds,
}

/// Detect the best available image protocol for the current terminal.
///
/// Checks environment variables in order of specificity:
/// 1. `TERM_PROGRAM` for known terminals (iTerm2, kitty, WezTerm, Ghostty)
/// 2. `KITTY_WINDOW_ID` for kitty
/// 3. Falls back to `None`
#[must_use]
pub fn detect_protocol() -> ImageProtocol {
    let environment = ProtocolEnvironment::from_process();
    let protocol = detect_protocol_from_environment(&environment);
    debug_assert!(protocol_is_supported(protocol));
    protocol
}

/// Writes one already prepared image to the controlling terminal.
///
/// This optional convenience edge never falls back to stdout. Preparation,
/// decode, and admission have completed before the terminal is acquired.
pub fn write_prepared_to_controlling_terminal(
    prepared: &PreparedTerminalImage,
) -> Result<TerminalImageWriteOutcome, TerminalImageEffectError> {
    let mut terminal = open_tty().map_err(|_| {
        TerminalImageEffectError::TerminalUnavailable(TerminalImageError::plain(
            TerminalImageErrorCode::TerminalUnavailable,
        ))
    })?;
    write_prepared_terminal_image(&mut terminal, prepared).map_err(TerminalImageEffectError::Writer)
}

/// Lossy compatibility wrapper using conservative finite defaults.
///
/// New integrations should call [`prepare_terminal_image`] and then choose an
/// explicit writer. Any admission, preparation, terminal, or writer failure is
/// mapped to `None`; rejected requests never acquire a terminal or write bytes.
#[must_use]
pub fn render_image_to_terminal(
    request: TerminalImageRenderRequest<'_>,
) -> Option<TerminalImageRows> {
    let prepared = prepare_terminal_image(
        CheckedTerminalImageRequest {
            data: request.data,
            protocol: request.protocol,
            bounds: request.bounds,
        },
        &TerminalImageLimits::conservative(),
    )
    .ok()?;
    write_prepared_to_controlling_terminal(&prepared)
        .ok()
        .map(|outcome| outcome.rows)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProtocolEnvironment {
    term_program: Option<String>,
    has_kitty_window_id: bool,
    has_sixel_override: bool,
    term: Option<String>,
}

impl ProtocolEnvironment {
    fn from_process() -> Self {
        Self {
            term_program: std::env::var(TERM_PROGRAM_ENV).ok(),
            has_kitty_window_id: std::env::var(KITTY_WINDOW_ID_ENV).is_ok(),
            has_sixel_override: std::env::var(RAT_IMAGE_SIXEL_ENV).is_ok(),
            term: std::env::var(TERM_ENV).ok(),
        }
    }

    #[cfg(test)]
    pub(crate) fn test_only(
        term_program: Option<String>,
        has_kitty_window_id: bool,
        has_sixel_override: bool,
        term: Option<String>,
    ) -> Self {
        Self {
            term_program,
            has_kitty_window_id,
            has_sixel_override,
            term,
        }
    }
}

pub(crate) fn detect_protocol_from_environment(environment: &ProtocolEnvironment) -> ImageProtocol {
    if let Some(protocol) = environment
        .term_program
        .as_deref()
        .and_then(protocol_from_term_program)
    {
        debug_assert!(protocol != ImageProtocol::None);
        return protocol;
    }

    if environment.has_kitty_window_id {
        return ImageProtocol::Kitty;
    }

    if environment.has_sixel_override
        || environment.term.as_deref().is_some_and(term_supports_sixel)
    {
        return ImageProtocol::Sixel;
    }

    ImageProtocol::None
}

fn protocol_from_term_program(term_program: &str) -> Option<ImageProtocol> {
    match term_program {
        TERM_PROGRAM_I_TERM_APP => Some(ImageProtocol::Iterm2),
        TERM_PROGRAM_WEZTERM | TERM_PROGRAM_KITTY | TERM_PROGRAM_GHOSTTY => {
            Some(ImageProtocol::Kitty)
        }
        TERM_PROGRAM_FOOT => Some(ImageProtocol::Sixel),
        _ => None,
    }
}

fn term_supports_sixel(term: &str) -> bool {
    term.contains(TERM_MLTERM_FRAGMENT) || term.contains(TERM_YAFT_FRAGMENT)
}

const fn protocol_is_supported(protocol: ImageProtocol) -> bool {
    matches!(
        protocol,
        ImageProtocol::Kitty | ImageProtocol::Iterm2 | ImageProtocol::Sixel | ImageProtocol::None
    )
}

fn open_tty() -> std::io::Result<Box<dyn std::io::Write>> {
    std::fs::OpenOptions::new()
        .write(true)
        .open(CONTROLLING_TTY_PATH)
        .map(|file| Box::new(file) as Box<dyn std::io::Write>)
}
