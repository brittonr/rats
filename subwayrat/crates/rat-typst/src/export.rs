mod color;
mod document;
#[cfg(test)]
mod tests;

/// Measurement type used by Typst exporter options.
pub type Dimension = f32;

/// Default monospace font emitted in the Typst prelude.
pub const DEFAULT_FONT_FAMILY: &str = "DejaVu Sans Mono";
/// Default Typst text size in points.
pub const DEFAULT_FONT_SIZE_PT: Dimension = 10.0;
/// Default terminal cell width in em units.
pub const DEFAULT_CELL_WIDTH_EM: Dimension = 0.62;
/// Default terminal cell height in em units.
pub const DEFAULT_CELL_HEIGHT_EM: Dimension = 1.15;
/// Default Typst page margin in points.
pub const DEFAULT_PAGE_MARGIN_PT: Dimension = 0.0;

/// Export settings for converting a ratatui buffer into Typst.
#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    /// Font family used for terminal cells.
    pub font_family: String,
    /// Font size in Typst points.
    pub font_size_pt: Dimension,
    /// Terminal cell width in em units.
    pub cell_width_em: Dimension,
    /// Terminal cell height in em units.
    pub cell_height_em: Dimension,
    /// Page margin in Typst points.
    pub page_margin_pt: Dimension,
    /// Foreground color used when ratatui cells have reset foreground.
    pub default_fg: ratatui::style::Color,
    /// Background color used when ratatui cells have reset background.
    pub default_bg: ratatui::style::Color,
    /// Whether trailing blank reset cells are omitted from each row.
    pub trim_trailing_blank_cells: bool,
}

impl Options {
    /// Build default exporter options.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the monospace font family.
    pub fn with_font_family(mut self, font_family: impl Into<String>) -> Self {
        self.font_family = font_family.into();
        self
    }

    /// Set the font size in Typst points.
    pub fn with_font_size_pt(mut self, font_size_pt: Dimension) -> Self {
        self.font_size_pt = font_size_pt;
        self
    }

    /// Set terminal cell size in em units.
    pub fn with_cell_size_em(
        mut self,
        cell_width_em: Dimension,
        cell_height_em: Dimension,
    ) -> Self {
        self.cell_width_em = cell_width_em;
        self.cell_height_em = cell_height_em;
        self
    }

    /// Set the page margin in Typst points.
    pub fn with_page_margin_pt(mut self, page_margin_pt: Dimension) -> Self {
        self.page_margin_pt = page_margin_pt;
        self
    }

    /// Set default colors used for reset foreground/background cells.
    pub fn with_default_colors(
        mut self,
        default_fg: ratatui::style::Color,
        default_bg: ratatui::style::Color,
    ) -> Self {
        self.default_fg = default_fg;
        self.default_bg = default_bg;
        self
    }

    /// Enable or disable trimming of trailing blank reset cells.
    pub fn with_trim_trailing_blank_cells(mut self, trim: bool) -> Self {
        self.trim_trailing_blank_cells = trim;
        self
    }

    /// Validate options before export.
    pub fn validate(&self) -> Result<(), Error> {
        if self.font_family.trim().is_empty() {
            return Err(Error::EmptyFontFamily);
        }
        validate_positive_dimension("font_size_pt", self.font_size_pt)?;
        validate_positive_dimension("cell_width_em", self.cell_width_em)?;
        validate_positive_dimension("cell_height_em", self.cell_height_em)?;
        validate_non_negative_dimension("page_margin_pt", self.page_margin_pt)?;
        Ok(())
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            font_family: DEFAULT_FONT_FAMILY.to_string(),
            font_size_pt: DEFAULT_FONT_SIZE_PT,
            cell_width_em: DEFAULT_CELL_WIDTH_EM,
            cell_height_em: DEFAULT_CELL_HEIGHT_EM,
            page_margin_pt: DEFAULT_PAGE_MARGIN_PT,
            default_fg: ratatui::style::Color::Rgb(
                color::DEFAULT_TEXT_RGB.red,
                color::DEFAULT_TEXT_RGB.green,
                color::DEFAULT_TEXT_RGB.blue,
            ),
            default_bg: ratatui::style::Color::Reset,
            trim_trailing_blank_cells: true,
        }
    }
}

/// Error returned when Typst export options are invalid.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// Font family was empty or whitespace.
    EmptyFontFamily,
    /// Numeric option was not finite.
    NonFiniteDimension { name: &'static str },
    /// Numeric option required a positive value.
    NonPositiveDimension {
        name: &'static str,
        value: Dimension,
    },
    /// Numeric option required a non-negative value.
    NegativeDimension {
        name: &'static str,
        value: Dimension,
    },
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyFontFamily => f.write_str("font_family must not be empty"),
            Self::NonFiniteDimension { name } => write!(f, "{name} must be finite"),
            Self::NonPositiveDimension { name, value } => {
                write!(f, "{name} must be positive, got {value}")
            }
            Self::NegativeDimension { name, value } => {
                write!(f, "{name} must be non-negative, got {value}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Render a ratatui frame into a standalone Typst document.
pub fn render_to_typst<F>(size: ratatui::layout::Size, draw: F) -> Result<String, Error>
where
    F: FnOnce(&mut ratatui::Frame<'_>),
{
    render_to_typst_with(size, &Options::default(), draw)
}

/// Render a ratatui frame into Typst with caller-provided options.
pub fn render_to_typst_with<F>(
    size: ratatui::layout::Size,
    options: &Options,
    draw: F,
) -> Result<String, Error>
where
    F: FnOnce(&mut ratatui::Frame<'_>),
{
    let backend = crate::backend::Capture::new(size.width, size.height);
    let mut terminal = match ratatui::Terminal::new(backend) {
        Ok(terminal) => terminal,
        Err(error) => match error {},
    };
    match terminal.draw(draw) {
        Ok(_) => {}
        Err(error) => match error {},
    }
    terminal.backend().to_typst_document_with(options)
}

/// Convert a ratatui buffer into a standalone Typst document.
pub fn buffer_to_typst(
    buffer: &ratatui::buffer::Buffer,
    options: &Options,
) -> Result<String, Error> {
    options.validate()?;
    Ok(document::render(buffer, options))
}

fn validate_positive_dimension(name: &'static str, value: Dimension) -> Result<(), Error> {
    validate_finite_dimension(name, value)?;
    if value <= 0.0 {
        return Err(Error::NonPositiveDimension { name, value });
    }
    Ok(())
}

fn validate_non_negative_dimension(name: &'static str, value: Dimension) -> Result<(), Error> {
    validate_finite_dimension(name, value)?;
    if value < 0.0 {
        return Err(Error::NegativeDimension { name, value });
    }
    Ok(())
}

fn validate_finite_dimension(name: &'static str, value: Dimension) -> Result<(), Error> {
    if !value.is_finite() {
        return Err(Error::NonFiniteDimension { name });
    }
    Ok(())
}
