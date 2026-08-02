mod color;
mod document;
#[cfg(test)]
mod tests;

/// Nonnegative finite measurement in Typst points.
#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub struct TypstPoints(f32);

impl TypstPoints {
    /// Validates a nonnegative point measurement.
    pub fn try_new(value: f32) -> Result<Self, Error> {
        validate_finite_dimension("points", value)?;
        if value < 0.0 {
            return Err(Error::NegativeDimension {
                name: "points",
                value,
            });
        }
        Ok(Self(value))
    }

    const fn trusted(value: f32) -> Self {
        Self(value)
    }

    /// Returns the point scalar.
    pub const fn get(self) -> f32 {
        self.0
    }
}

/// Positive finite font size in Typst points.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct PositiveTypstPoints(TypstPoints);

impl PositiveTypstPoints {
    /// Validates a positive point measurement.
    pub fn try_new(value: f32) -> Result<Self, Error> {
        validate_positive_dimension("font_size_pt", value)?;
        Ok(Self(TypstPoints::trusted(value)))
    }

    const fn trusted(value: f32) -> Self {
        Self(TypstPoints::trusted(value))
    }

    /// Returns the point scalar.
    pub const fn get(self) -> f32 {
        self.0.get()
    }
}

/// Positive finite measurement in Typst em units.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct TypstEm(f32);

impl TypstEm {
    /// Validates a positive em measurement.
    pub fn try_new(value: f32) -> Result<Self, Error> {
        validate_positive_dimension("em", value)?;
        Ok(Self(value))
    }

    const fn trusted(value: f32) -> Self {
        Self(value)
    }

    /// Returns the em scalar.
    pub const fn get(self) -> f32 {
        self.0
    }
}

/// Default monospace font emitted in the Typst prelude.
pub const DEFAULT_FONT_FAMILY: &str = "DejaVu Sans Mono";
/// Default Typst text size in positive points.
pub const DEFAULT_FONT_SIZE_PT: PositiveTypstPoints = PositiveTypstPoints::trusted(10.0);
/// Default terminal cell width in positive em units.
pub const DEFAULT_CELL_WIDTH_EM: TypstEm = TypstEm::trusted(0.62);
/// Default terminal cell height in positive em units.
pub const DEFAULT_CELL_HEIGHT_EM: TypstEm = TypstEm::trusted(1.15);
/// Default Typst page margin in nonnegative points.
pub const DEFAULT_PAGE_MARGIN_PT: TypstPoints = TypstPoints::trusted(0.0);

/// Export settings for converting a ratatui buffer into Typst.
#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    /// Font family used for terminal cells.
    pub font_family: String,
    /// Positive font size in Typst points.
    pub font_size: PositiveTypstPoints,
    /// Positive terminal cell width in em units.
    pub cell_width: TypstEm,
    /// Positive terminal cell height in em units.
    pub cell_height: TypstEm,
    /// Nonnegative page margin in Typst points.
    pub page_margin: TypstPoints,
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

    /// Set the validated font size.
    pub const fn with_font_size(mut self, font_size: PositiveTypstPoints) -> Self {
        self.font_size = font_size;
        self
    }

    /// Validate and set a compatibility font-size scalar in points.
    pub fn try_with_font_size_pt(self, value: f32) -> Result<Self, Error> {
        PositiveTypstPoints::try_new(value).map(|font_size| self.with_font_size(font_size))
    }

    /// Set validated terminal cell dimensions.
    pub const fn with_cell_size(mut self, width: TypstEm, height: TypstEm) -> Self {
        self.cell_width = width;
        self.cell_height = height;
        self
    }

    /// Validate and set compatibility terminal cell dimensions in em.
    pub fn try_with_cell_size_em(self, width: f32, height: f32) -> Result<Self, Error> {
        let width = TypstEm::try_new(width).map_err(|error| error.with_name("cell_width_em"))?;
        let height = TypstEm::try_new(height).map_err(|error| error.with_name("cell_height_em"))?;
        Ok(self.with_cell_size(width, height))
    }

    /// Set the validated page margin.
    pub const fn with_page_margin(mut self, page_margin: TypstPoints) -> Self {
        self.page_margin = page_margin;
        self
    }

    /// Validate and set a compatibility page margin in points.
    pub fn try_with_page_margin_pt(self, value: f32) -> Result<Self, Error> {
        TypstPoints::try_new(value)
            .map_err(|error| error.with_name("page_margin_pt"))
            .map(|margin| self.with_page_margin(margin))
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
    pub const fn with_trim_trailing_blank_cells(mut self, trim: bool) -> Self {
        self.trim_trailing_blank_cells = trim;
        self
    }

    /// Validate nonnumeric option invariants before export.
    pub fn validate(&self) -> Result<(), Error> {
        if self.font_family.trim().is_empty() {
            return Err(Error::EmptyFontFamily);
        }
        Ok(())
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            font_family: DEFAULT_FONT_FAMILY.to_string(),
            font_size: DEFAULT_FONT_SIZE_PT,
            cell_width: DEFAULT_CELL_WIDTH_EM,
            cell_height: DEFAULT_CELL_HEIGHT_EM,
            page_margin: DEFAULT_PAGE_MARGIN_PT,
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
    NonPositiveDimension { name: &'static str, value: f32 },
    /// Numeric option required a non-negative value.
    NegativeDimension { name: &'static str, value: f32 },
}

impl Error {
    fn with_name(self, name: &'static str) -> Self {
        match self {
            Self::NonFiniteDimension { .. } => Self::NonFiniteDimension { name },
            Self::NonPositiveDimension { value, .. } => Self::NonPositiveDimension { name, value },
            Self::NegativeDimension { value, .. } => Self::NegativeDimension { name, value },
            Self::EmptyFontFamily => Self::EmptyFontFamily,
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyFontFamily => formatter.write_str("font_family must not be empty"),
            Self::NonFiniteDimension { name } => write!(formatter, "{name} must be finite"),
            Self::NonPositiveDimension { name, value } => {
                write!(formatter, "{name} must be positive, got {value}")
            }
            Self::NegativeDimension { name, value } => {
                write!(formatter, "{name} must be non-negative, got {value}")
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

fn validate_positive_dimension(name: &'static str, value: f32) -> Result<(), Error> {
    validate_finite_dimension(name, value)?;
    if value <= 0.0 {
        return Err(Error::NonPositiveDimension { name, value });
    }
    Ok(())
}

fn validate_finite_dimension(name: &'static str, value: f32) -> Result<(), Error> {
    if !value.is_finite() {
        return Err(Error::NonFiniteDimension { name });
    }
    Ok(())
}
