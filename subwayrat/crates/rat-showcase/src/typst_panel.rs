//! Default-off Typst preview tab for the showcase shell.
//!
//! The panel owns a [`Preview`], the fixture source, and the caller-selected
//! terminal protocol facts. Compilation and rasterization happen only when the
//! shell calls [`TypstPreviewPanel::refresh`], navigation methods, or
//! [`TypstPreviewPanel::set_protocol`]. Painting runs [`PreviewWidget`] and the
//! panel help line; it never compiles, rasterizes, or writes protocol bytes.
//!
//! The shell owns the writer and the reserved image rectangle. After a draw,
//! `rat-showcase` asks the panel to write one pending image at the rectangle it
//! last painted. Kitty uses the checked delete/re-place seam; iTerm2, Sixel,
//! and the text placeholder use `Preview::write_image`. Live replacement and
//! reply isolation are not asserted here; that evidence belongs to the #36
//! oracle, which is still blocked on `libghostty-vt` (#48).

use std::io::{self, Write};

use crossterm::cursor::MoveTo;
use crossterm::queue;
use rat_typst::{
    CompilerOptions, Datetime, ImageOptions, ImageProtocol, KittyImageKey, Preview, PreviewOptions,
    PreviewWidget, TerminalCellHeight, TerminalCellWidth, TerminalImageBounds, TerminalImageLimits,
};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::widgets::Widget;

#[cfg(test)]
use rat_typst::PreviewStats;

const FIXED_YEAR: i32 = 2024;
const FIXED_MONTH: u8 = 1;
const FIXED_DAY: u8 = 1;
/// Status plus up to three diagnostic rows.
const PANEL_HEADER_ROWS: u16 = 4;
/// Title, tab bar, content border, status bar, panel header, and help line.
const PANEL_CHROME_ROWS: u16 = 9;
const KITTY_IMAGE_ID: u32 = 41;
const KITTY_PLACEMENT_ID: u32 = 1;
const PANEL_HELP: &str = " n/p page  r recompile  1 kitty  2 iterm2  3 sixel  4 placeholder ";

/// The two-page demo source. The fixed date makes the raster deterministic.
pub(crate) const PANEL_SOURCE: &str = "\
= Rats Typst preview

This page was compiled in process with Typst 0.15.1, rasterized through
`typst-render`, and prepared by `rat-image` for the selected protocol.

$ sum_(i=1)^n i = (n(n+1))/2 $

#pagebreak()

== Second page

Page changes reuse the cached raster while the compiled document is unchanged.
Compile and raster never run on the ratatui draw path.

- `n` / `p` selects the next or previous page
- `r` recompiles the source
- `1`-`4` selects Kitty, iTerm2, Sixel, or the text placeholder

#datetime.today().display()
";

/// One Typst preview panel: compiled document, selected page, and protocol facts.
pub(crate) struct TypstPreviewPanel {
    preview: Preview,
    protocol: ImageProtocol,
    bounds: TerminalImageBounds,
    limits: TerminalImageLimits,
    kitty_key: KittyImageKey,
    image_area: Option<Rect>,
    pending_emit: bool,
    last_error: Option<String>,
}

impl TypstPreviewPanel {
    /// Creates the panel with the text placeholder selected and an 80x24 bound.
    pub(crate) fn new() -> Self {
        let today = Datetime::from_ymd(FIXED_YEAR, FIXED_MONTH, FIXED_DAY)
            .expect("showcase fixed date is valid");
        let bounds =
            TerminalImageBounds::new(TerminalCellWidth::new(80), TerminalCellHeight::new(24));
        let limits = TerminalImageLimits::conservative();
        let mut preview = Preview::new(PreviewOptions {
            compiler: CompilerOptions::new().with_today(today),
            image: ImageOptions {
                protocol: ImageProtocol::None,
                bounds,
                limits: limits.clone(),
            },
            ..PreviewOptions::default()
        });
        preview.set_source(PANEL_SOURCE);
        Self {
            preview,
            protocol: ImageProtocol::None,
            bounds,
            limits,
            kitty_key: KittyImageKey::try_new(KITTY_IMAGE_ID, KITTY_PLACEMENT_ID)
                .expect("showcase kitty key is valid"),
            image_area: None,
            pending_emit: false,
            last_error: None,
        }
    }

    /// Compiles when the source or appearance changed, then marks the page for
    /// the next post-draw emission.
    pub(crate) fn ensure_ready(&mut self) {
        if self.preview.needs_refresh() {
            self.refresh();
        }
    }

    /// Forces a compile and prepare, keeping the last good page on failure.
    pub(crate) fn refresh(&mut self) {
        match self.preview.refresh() {
            Ok(report) => {
                self.last_error = None;
                self.pending_emit = report.compiled && report.image.is_some();
            }
            Err(error) => {
                self.pending_emit = false;
                self.last_error = Some(error.to_string());
            }
        }
    }

    /// Advances one page and marks the prepared page for emission.
    pub(crate) fn next_page(&mut self) {
        let result = self.preview.next_page();
        self.apply_navigation(result);
    }

    /// Moves back one page and marks the prepared page for emission.
    pub(crate) fn previous_page(&mut self) {
        let result = self.preview.previous_page();
        self.apply_navigation(result);
    }

    fn apply_navigation(
        &mut self,
        result: Result<Option<rat_typst::PreparedPage>, rat_typst::PreviewError>,
    ) {
        match result {
            Ok(Some(_)) => {
                self.last_error = None;
                self.pending_emit = true;
            }
            Ok(None) => {}
            Err(error) => {
                self.pending_emit = false;
                self.last_error = Some(error.to_string());
            }
        }
    }

    /// Replaces the caller-supplied terminal protocol facts and re-prepares the
    /// cached raster under the new bounds.
    pub(crate) fn set_protocol(&mut self, protocol: ImageProtocol) {
        if protocol == self.protocol {
            return;
        }
        self.protocol = protocol;
        self.preview.set_image_options(self.image_options());
        match self.preview.prepare() {
            Ok(Some(_)) => {
                self.last_error = None;
                self.pending_emit = true;
            }
            Ok(None) => {}
            Err(error) => {
                self.pending_emit = false;
                self.last_error = Some(error.to_string());
            }
        }
    }

    /// Updates the reserved image bounds after a viewport message.
    pub(crate) fn set_viewport(&mut self, columns: u16, rows: u16) {
        let height = rows.saturating_sub(PANEL_CHROME_ROWS).max(1);
        let bounds = TerminalImageBounds::new(
            TerminalCellWidth::new(columns.max(1)),
            TerminalCellHeight::new(height),
        );
        if bounds == self.bounds {
            return;
        }
        self.bounds = bounds;
        if self.preview.document().is_none() {
            return;
        }
        self.preview.set_image_options(self.image_options());
        match self.preview.prepare() {
            Ok(Some(_)) => {
                self.last_error = None;
                self.pending_emit = true;
            }
            Ok(None) => {}
            Err(error) => {
                self.pending_emit = false;
                self.last_error = Some(error.to_string());
            }
        }
    }

    fn image_options(&self) -> ImageOptions {
        ImageOptions {
            protocol: self.protocol,
            bounds: self.bounds,
            limits: self.limits.clone(),
        }
    }

    /// Paints cached status, diagnostics, and the help line. Returns the
    /// rectangle reserved for the next image emission.
    pub(crate) fn paint(&self, area: Rect, buffer: &mut Buffer) -> Option<Rect> {
        if area.width == 0 || area.height == 0 {
            return None;
        }
        let header_height = area.height.min(PANEL_HEADER_ROWS);
        let status_area = Rect::new(area.x, area.y, area.width, header_height);
        PreviewWidget::new(&self.preview).render(status_area, buffer);

        if let Some(error) = &self.last_error {
            let diagnostic_rows = u16::try_from(self.preview.diagnostics().len().min(3))
                .unwrap_or(PANEL_HEADER_ROWS - 1);
            let row = area
                .y
                .saturating_add(1)
                .saturating_add(diagnostic_rows)
                .min(status_area.bottom().saturating_sub(1));
            buffer.set_stringn(
                area.x,
                row,
                &format!("typst error: {error}"),
                usize::from(area.width),
                Style::default().add_modifier(Modifier::DIM),
            );
        }

        let help_row = area.y.saturating_add(area.height.saturating_sub(1));
        buffer.set_stringn(
            area.x,
            help_row,
            PANEL_HELP,
            usize::from(area.width),
            Style::default().add_modifier(Modifier::DIM),
        );

        let top = area.y.saturating_add(header_height);
        let bottom = help_row;
        if top >= bottom {
            return None;
        }
        Some(Rect::new(area.x, top, area.width, bottom - top))
    }

    /// Records the rectangle the last draw reserved for the image.
    pub(crate) fn record_image_area(&mut self, area: Option<Rect>) {
        self.image_area = area;
    }

    /// Whether a prepared image is waiting for the post-draw writer.
    pub(crate) fn has_pending_emit(&self) -> bool {
        self.pending_emit
    }

    /// Writes one pending image at the last painted rectangle.
    ///
    /// The caller supplies the writer. Kitty reuses one caller-owned key so a
    /// page change replaces the placement instead of stacking it; iTerm2,
    /// Sixel, and the placeholder use the checked `Preview::write_image` path.
    pub(crate) fn write_pending(&mut self, writer: &mut impl Write) -> io::Result<bool> {
        if !self.pending_emit {
            return Ok(false);
        }
        let Some(area) = self.image_area else {
            return Ok(false);
        };
        queue!(writer, MoveTo(area.x, area.y))?;
        let result = match self.protocol {
            ImageProtocol::Kitty => {
                self.preview
                    .write_kitty_replacement(writer, self.kitty_key, false)
            }
            ImageProtocol::Iterm2 | ImageProtocol::Sixel | ImageProtocol::None => {
                self.preview.write_image(writer)
            }
        };
        match result {
            Ok(_) => {
                self.pending_emit = false;
                self.last_error = None;
                Ok(true)
            }
            Err(error) => {
                self.last_error = Some(error.to_string());
                Err(io::Error::other(error))
            }
        }
    }

    /// Preview counters, exposed for draw-path purity tests.
    #[cfg(test)]
    pub(crate) const fn stats(&self) -> PreviewStats {
        self.preview.stats()
    }

    /// Replaces the fixture source. Tests use this to exercise failure paths.
    #[cfg(test)]
    pub(crate) fn set_source(&mut self, source: impl Into<String>) {
        self.preview.set_source(source);
    }

    /// Selected page and page count, exposed for navigation tests.
    #[cfg(test)]
    pub(crate) fn page_indices(&self) -> (usize, usize) {
        (self.preview.page_index(), self.preview.page_count())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn painted_panel(protocol: ImageProtocol) -> (TypstPreviewPanel, Rect) {
        let mut panel = TypstPreviewPanel::new();
        panel.set_viewport(80, 24);
        panel.refresh();
        panel.set_protocol(protocol);
        let area = Rect::new(0, 2, 80, 20);
        let mut buffer = Buffer::empty(area);
        let image = panel.paint(area, &mut buffer).expect("reserved image area");
        panel.record_image_area(Some(image));
        (panel, image)
    }

    #[test]
    fn panel_compiles_the_two_page_fixture_and_paints_without_work() {
        let _guard = lock();
        let mut panel = TypstPreviewPanel::new();
        panel.set_viewport(80, 24);
        panel.refresh();
        assert_eq!(panel.page_indices(), (0, 2));

        let before = panel.stats();
        let area = Rect::new(0, 0, 80, 20);
        let mut buffer = Buffer::empty(area);
        let image = panel.paint(area, &mut buffer).expect("image area");
        assert_eq!(image.y, PANEL_HEADER_ROWS);
        panel.record_image_area(Some(image));

        assert_eq!(panel.stats(), before);
        let painted: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
        assert!(painted.contains("typst: page 1/2"));
        assert!(painted.contains("text placeholder"));
        assert!(painted.contains("n/p page"));
    }

    #[test]
    fn navigation_advances_and_returns_to_the_cached_page() {
        let _guard = lock();
        let mut panel = TypstPreviewPanel::new();
        panel.set_viewport(80, 24);
        panel.refresh();
        let first = panel.stats();

        panel.next_page();
        assert_eq!(panel.page_indices(), (1, 2));
        let after_next = panel.stats();
        assert!(after_next.rasters > first.rasters);

        panel.previous_page();
        assert_eq!(panel.page_indices(), (0, 2));
        assert!(panel.stats().raster_cache_hits > 0);
    }

    #[test]
    fn every_supplied_protocol_prepares_admitted_bytes() {
        let _guard = lock();
        for (protocol, prefix) in [
            (ImageProtocol::Kitty, "\u{1b}_G"),
            (ImageProtocol::Iterm2, "\u{1b}]1337;File="),
            (ImageProtocol::Sixel, "\u{1b}P0;1;0q"),
            (ImageProtocol::None, "[Image: "),
        ] {
            let (mut panel, _) = painted_panel(protocol);
            let mut written = Vec::new();
            assert!(
                panel.write_pending(&mut written).expect("protocol bytes"),
                "{protocol:?} should emit"
            );
            let text = String::from_utf8_lossy(&written);
            assert!(
                text.contains(prefix),
                "{protocol:?} did not produce {prefix:?}: {}",
                &text[..text.len().min(80)]
            );
            assert!(
                !panel.write_pending(&mut Vec::new()).expect("no rerun"),
                "a consumed image is not emitted twice"
            );
        }
    }

    #[test]
    fn compile_failure_keeps_the_last_good_page() {
        let _guard = lock();
        let mut panel = TypstPreviewPanel::new();
        panel.set_viewport(80, 24);
        panel.refresh();
        let (page, pages) = panel.page_indices();
        let good = panel
            .preview
            .prepared()
            .expect("good page")
            .rendered()
            .content_hash();

        panel.set_source("#panic(\"preview failure\")");
        panel.refresh();

        assert_eq!(panel.page_indices(), (page, pages));
        assert!(
            panel.last_error.is_none(),
            "compile diagnostics are typed, not an adapter error"
        );
        assert_eq!(
            panel
                .preview
                .prepared()
                .expect("last good page")
                .rendered()
                .content_hash(),
            good
        );
        assert!(
            panel
                .preview
                .diagnostics()
                .iter()
                .any(|diagnostic| diagnostic.severity == rat_typst::DiagnosticSeverity::Error)
        );
    }

    #[test]
    fn resize_updates_the_bounds_without_changing_the_raster() {
        let _guard = lock();
        let mut panel = TypstPreviewPanel::new();
        panel.set_viewport(120, 40);
        panel.refresh();
        let page = panel
            .preview
            .prepared()
            .expect("prepared page")
            .rendered()
            .content_hash();

        panel.set_viewport(100, 30);
        assert_eq!(
            panel
                .preview
                .prepared()
                .expect("re-prepared page")
                .rendered()
                .content_hash(),
            page,
            "the raster is unchanged; only the admitted terminal bounds moved"
        );
        assert_eq!(panel.bounds.max_width, TerminalCellWidth::new(100));
        assert_eq!(panel.bounds.max_height, TerminalCellHeight::new(21));
    }
}
