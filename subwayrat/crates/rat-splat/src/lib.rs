//! Ratatui splat view: half-block cells by default, plus a checked
//! `rat-image` presentation for Kitty, iTerm2 or Sixel terminals.
//!
//! The widget paints an already completed [`splat_core::RgbaImage`]; camera
//! motion, re-sorting and re-rasterizing happen in the caller's update path,
//! never inside `Widget::render`. Camera input is expressed as the typed
//! [`SplatCameraInput`] messages and applied to an [`OrbitCamera`].

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::Widget;
use splat_core::{
    Camera, ChunkLayout, LodOptions, LodTarget, RenderOptions, RgbaImage, SplatError, SplatScene,
    Viewport, render_scene, render_scene_with_chunks,
};

pub mod orbit;

pub use orbit::{OrbitCamera, SplatCameraInput};

#[cfg(feature = "png-export")]
pub mod present;

#[cfg(feature = "png-export")]
pub use present::{SplatImageFallback, SplatImageOptions, SplatPresentation};

#[cfg(feature = "png-export")]
pub use rat_image::{
    ImageProtocol, PreparedTerminalImage, TerminalCellHeight, TerminalCellWidth,
    TerminalImageBounds, TerminalImageError, TerminalImageErrorCode, TerminalImageFormat,
    TerminalImageLimitClass, TerminalImageLimitInput, TerminalImageLimits, TerminalImageRows,
    TerminalImageWriteError, TerminalImageWriteOutcome, write_prepared_terminal_image,
};

/// Colour depth for the half-block path.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HalfBlockStyle {
    /// 24-bit foreground and background colours.
    #[default]
    TrueColor,
    /// xterm-256 palette quantisation for terminals without true colour.
    Ansi256,
}

/// The last completed splat frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplatFrame {
    image: RgbaImage,
}

impl SplatFrame {
    /// Wraps a completed image.
    #[must_use]
    pub const fn from_image(image: RgbaImage) -> Self {
        Self { image }
    }

    /// Rasterizes `scene` for `cell_width` by `cell_height` terminal cells.
    ///
    /// Each cell carries two vertical pixels, so the output image is
    /// `cell_width` by `2 * cell_height` pixels. Call this from the update
    /// path when the camera changed, then paint [`SplatWidget`] from the
    /// stored frame.
    ///
    /// # Errors
    ///
    /// Propagates camera, viewport and pixel-budget errors from `splat-core`.
    pub fn render(
        scene: &SplatScene,
        camera: &Camera,
        cell_width: u16,
        cell_height: u16,
    ) -> Result<Self, SplatError> {
        Self::render_with_options(
            scene,
            camera,
            cell_width,
            cell_height,
            &RenderOptions::default(),
        )
    }

    /// Rasterizes with explicit render options, including the LOD budget.
    ///
    /// # Errors
    ///
    /// Propagates camera, viewport and pixel-budget errors from `splat-core`.
    pub fn render_with_options(
        scene: &SplatScene,
        camera: &Camera,
        cell_width: u16,
        cell_height: u16,
        options: &RenderOptions,
    ) -> Result<Self, SplatError> {
        let pixel_height = u32::from(cell_height).saturating_mul(2);
        let image = render_scene(
            scene,
            camera,
            Viewport::new(u32::from(cell_width), pixel_height),
            options,
        )?;
        Ok(Self { image })
    }

    /// Rasterizes through an orbit camera's projection.
    ///
    /// # Errors
    ///
    /// Propagates camera, viewport and pixel-budget errors from `splat-core`.
    pub fn render_orbit(
        scene: &SplatScene,
        orbit: &OrbitCamera,
        cell_width: u16,
        cell_height: u16,
    ) -> Result<Self, SplatError> {
        Self::render_orbit_with_options(
            scene,
            orbit,
            cell_width,
            cell_height,
            &RenderOptions::default(),
        )
    }

    /// Rasterizes through an orbit camera with explicit render options.
    ///
    /// # Errors
    ///
    /// Propagates camera, viewport and pixel-budget errors from `splat-core`.
    pub fn render_orbit_with_options(
        scene: &SplatScene,
        orbit: &OrbitCamera,
        cell_width: u16,
        cell_height: u16,
        options: &RenderOptions,
    ) -> Result<Self, SplatError> {
        Self::render_with_options(scene, &orbit.camera(), cell_width, cell_height, options)
    }

    /// Rasterizes through an orbit camera with a target splat budget.
    ///
    /// The terminal target caps the feed at [`LodTarget::Terminal`] and applies
    /// the target's opacity, size and viewport culling.
    ///
    /// # Errors
    ///
    /// Propagates camera, viewport and pixel-budget errors from `splat-core`.
    pub fn render_orbit_for_target(
        scene: &SplatScene,
        orbit: &OrbitCamera,
        cell_width: u16,
        cell_height: u16,
        target: LodTarget,
    ) -> Result<Self, SplatError> {
        let options = RenderOptions {
            lod: Some(LodOptions::for_target(target)),
            ..RenderOptions::default()
        };
        Self::render_orbit_with_options(scene, orbit, cell_width, cell_height, &options)
    }

    /// Rasterizes through an orbit camera with a prebuilt chunk layout.
    ///
    /// The layout must be built from the same scene and `options.lod` must be
    /// set; [`splat_core::render_scene_with_chunks`] enforces both.
    ///
    /// # Errors
    ///
    /// Propagates chunk, camera, viewport and pixel-budget errors from
    /// `splat-core`.
    pub fn render_orbit_with_chunks(
        scene: &SplatScene,
        orbit: &OrbitCamera,
        cell_width: u16,
        cell_height: u16,
        options: &RenderOptions,
        chunks: &ChunkLayout,
    ) -> Result<Self, SplatError> {
        Self::render_with_chunks(
            scene,
            &orbit.camera(),
            cell_width,
            cell_height,
            options,
            chunks,
        )
    }

    /// Rasterizes with an explicit camera and chunk layout.
    ///
    /// # Errors
    ///
    /// Propagates chunk, camera, viewport and pixel-budget errors from
    /// `splat-core`.
    pub fn render_with_chunks(
        scene: &SplatScene,
        camera: &Camera,
        cell_width: u16,
        cell_height: u16,
        options: &RenderOptions,
        chunks: &ChunkLayout,
    ) -> Result<Self, SplatError> {
        let pixel_height = u32::from(cell_height).saturating_mul(2);
        let image = render_scene_with_chunks(
            scene,
            camera,
            Viewport::new(u32::from(cell_width), pixel_height),
            options,
            chunks,
        )?;
        Ok(Self { image })
    }

    /// The completed RGBA image.
    #[must_use]
    pub const fn image(&self) -> &RgbaImage {
        &self.image
    }

    /// Encodes the frame as a PNG for the checked presentation in `rat-image`.
    ///
    /// [`SplatFrame::present`] calls this and then admits the bytes through
    /// `rat-image`; callers that already own a `rat-image` request may use the
    /// bytes directly.
    ///
    /// # Errors
    ///
    /// Returns the encoder's error for invalid dimensions or buffer sizes.
    #[cfg(feature = "png-export")]
    pub fn encode_png(&self) -> Result<Vec<u8>, png::EncodingError> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, self.image.width(), self.image.height());
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        encoder.set_filter(png::Filter::NoFilter);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(self.image.as_raw())?;
        writer.finish()?;
        Ok(bytes)
    }
}

/// Half-block painter for a completed frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplatWidget<'a> {
    frame: &'a RgbaImage,
    style: HalfBlockStyle,
}

impl<'a> SplatWidget<'a> {
    /// Paints `frame` with true colour.
    #[must_use]
    pub const fn new(frame: &'a RgbaImage) -> Self {
        Self {
            frame,
            style: HalfBlockStyle::TrueColor,
        }
    }

    /// Overrides the colour depth.
    #[must_use]
    pub const fn with_style(mut self, style: HalfBlockStyle) -> Self {
        self.style = style;
        self
    }
}

impl Widget for SplatWidget<'_> {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        self.paint(area, buffer);
    }
}

impl Widget for &SplatWidget<'_> {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        self.paint(area, buffer);
    }
}

impl SplatWidget<'_> {
    fn paint(&self, area: Rect, buffer: &mut Buffer) {
        if area.width == 0 || area.height == 0 || self.frame.width() == 0 {
            return;
        }
        for row in 0..area.height {
            for column in 0..area.width {
                let top = self.sample(column, row.saturating_mul(2), area);
                let bottom = self.sample(column, row.saturating_mul(2).saturating_add(1), area);
                let style = Style::default()
                    .fg(self.colour(top))
                    .bg(self.colour(bottom));
                let symbol = if top[3] == 0 && bottom[3] == 0 {
                    " "
                } else {
                    "▀"
                };
                buffer.set_string(area.x + column, area.y + row, symbol, style);
            }
        }
    }

    fn sample(&self, column: u16, row: u16, area: Rect) -> [u8; 4] {
        let source_width = u64::from(self.frame.width());
        let source_height = u64::from(self.frame.height());
        let target_width = u64::from(area.width.max(1));
        let target_height = u64::from(area.height.max(1)).saturating_mul(2);
        let source_x =
            (u64::from(column) * source_width / target_width).min(source_width.saturating_sub(1));
        let source_y =
            (u64::from(row) * source_height / target_height).min(source_height.saturating_sub(1));
        let Ok(x) = u32::try_from(source_x) else {
            return [0; 4];
        };
        let Ok(y) = u32::try_from(source_y) else {
            return [0; 4];
        };
        self.frame.pixel(x, y).unwrap_or([0; 4])
    }

    fn colour(&self, pixel: [u8; 4]) -> Color {
        let rgb = composited_over_black(pixel);
        match self.style {
            HalfBlockStyle::TrueColor => Color::Rgb(rgb[0], rgb[1], rgb[2]),
            HalfBlockStyle::Ansi256 => Color::Indexed(ansi256(rgb)),
        }
    }
}

fn composited_over_black(pixel: [u8; 4]) -> [u8; 3] {
    let alpha = u16::from(pixel[3]);
    if alpha == 255 {
        return [pixel[0], pixel[1], pixel[2]];
    }
    [
        ((u16::from(pixel[0]) * alpha) / 255) as u8,
        ((u16::from(pixel[1]) * alpha) / 255) as u8,
        ((u16::from(pixel[2]) * alpha) / 255) as u8,
    ]
}

fn ansi256(rgb: [u8; 3]) -> u8 {
    let [red, green, blue] = rgb.map(u16::from);
    if (red.abs_diff(green) < 8) && (green.abs_diff(blue) < 8) {
        let grey = (red + green + blue) / 3;
        if grey < 8 {
            return 16;
        }
        if grey > 248 {
            return 231;
        }
        return (232 + (grey - 8) * 24 / 240) as u8;
    }
    let level = |value: u16| -> u16 {
        if value < 48 {
            0
        } else if value < 115 {
            1
        } else {
            ((value - 35) / 40).min(5)
        }
    };
    (16 + 36 * level(red) + 6 * level(green) + level(blue)) as u8
}
