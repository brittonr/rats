//! One-page-at-a-time Typst preview through `rat-image`.
//!
//! Compilation and rasterization happen only when the caller invokes
//! [`Preview::refresh`], [`Preview::prepare`], or a navigation method. The
//! ratatui widget paints cached status and diagnostics only; it never touches
//! the Typst world or raster cache.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use blake3::Hasher;
use rat_image::{
    CheckedTerminalImageRequest, ImageProtocol, KittyImageKey, KittyImageSource, KittyPlacement,
    KittyTransmitRequest, PreparedKittyImage, PreparedTerminalImage, TerminalCellHeight,
    TerminalCellWidth, TerminalImageBounds, TerminalImageLimits, TerminalImageWriteError,
    TerminalImageWriteOutcome, prepare_kitty_cleanup, prepare_kitty_replace,
    prepare_terminal_image, write_prepared_kitty_image, write_prepared_terminal_image,
};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::widgets::Widget;

use crate::compile::{
    CompileAppearance, CompiledDocument, Compiler, CompilerOptions, Diagnostic, DiagnosticSeverity,
    PageMode, PreviewError, RasterOptions, RenderedPage,
};
use crate::theme::Theme;
use crate::watch::{SourceSnapshot, WatchError};

const CACHE_CAPACITY: usize = 32;
const DEFAULT_IMAGE_COLUMNS: u16 = 80;
const DEFAULT_IMAGE_ROWS: u16 = 24;

/// Terminal protocol and bounds used to prepare one page image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageOptions {
    /// Detected terminal protocol. [`ImageProtocol::None`] uses the checked
    /// text placeholder.
    pub protocol: ImageProtocol,
    /// Maximum terminal cell area.
    pub bounds: TerminalImageBounds,
    /// Checked resource profile from `rat-image`.
    pub limits: TerminalImageLimits,
}

impl Default for ImageOptions {
    fn default() -> Self {
        Self {
            protocol: ImageProtocol::None,
            bounds: TerminalImageBounds {
                max_width: TerminalCellWidth::new(DEFAULT_IMAGE_COLUMNS),
                max_height: TerminalCellHeight::new(DEFAULT_IMAGE_ROWS),
            },
            limits: TerminalImageLimits::conservative(),
        }
    }
}

/// Construction options for a [`Preview`].
#[derive(Debug, Clone)]
pub struct PreviewOptions {
    /// Compiler root and date policy.
    pub compiler: CompilerOptions,
    /// Theme tokens injected before the source.
    pub theme: Theme,
    /// Replace chromatic tokens with the monochrome recipe.
    pub no_color: bool,
    /// Per-page raster limits and scale.
    pub raster: RasterOptions,
    /// Terminal protocol and bounds.
    pub image: ImageOptions,
}

impl Default for PreviewOptions {
    fn default() -> Self {
        Self {
            compiler: CompilerOptions::default(),
            theme: Theme::default(),
            no_color: false,
            raster: RasterOptions::default(),
            image: ImageOptions::default(),
        }
    }
}

/// A rasterized page prepared for the detected terminal protocol.
#[derive(Debug, Clone)]
pub struct PreparedPage {
    rendered: Arc<RenderedPage>,
    image: PreparedTerminalImage,
}

impl PreparedPage {
    /// Rasterizes and prepares one page.
    pub fn prepare(rendered: RenderedPage, options: &ImageOptions) -> Result<Self, PreviewError> {
        Self::prepare_shared(Arc::new(rendered), options)
    }

    fn prepare_shared(
        rendered: Arc<RenderedPage>,
        options: &ImageOptions,
    ) -> Result<Self, PreviewError> {
        let request = CheckedTerminalImageRequest {
            data: rendered.png(),
            protocol: options.protocol,
            bounds: options.bounds,
        };
        let image = prepare_terminal_image(request, &options.limits)
            .map_err(PreviewError::TerminalImage)?;
        Ok(Self { rendered, image })
    }

    /// Rasterized page metadata and PNG bytes.
    #[must_use]
    pub fn rendered(&self) -> &RenderedPage {
        &self.rendered
    }

    /// Checked protocol bytes, including the text placeholder for
    /// [`ImageProtocol::None`].
    #[must_use]
    pub fn image(&self) -> &PreparedTerminalImage {
        &self.image
    }

    /// Rows the terminal must reserve for the image.
    #[must_use]
    pub fn rows(&self) -> u16 {
        self.image.rows().get()
    }

    /// Writes the protocol bytes to an application-owned writer.
    pub fn write_to(
        &self,
        writer: &mut impl std::io::Write,
    ) -> Result<TerminalImageWriteOutcome, TerminalImageWriteError> {
        write_prepared_terminal_image(writer, &self.image)
    }

    /// Writes the protocol bytes and classifies failures as [`PreviewError`].
    pub fn write_to_checked(
        &self,
        writer: &mut impl std::io::Write,
    ) -> Result<TerminalImageWriteOutcome, PreviewError> {
        self.write_to(writer).map_err(PreviewError::ImageWrite)
    }

    /// Prepares a checked Kitty delete/re-place for this page.
    ///
    /// The caller owns the key and should reuse it across page changes so the
    /// terminal replaces the placement instead of stacking images. The
    /// placement rectangle comes from the preview's admitted terminal bounds
    /// and this page's prepared rows.
    pub fn prepare_kitty_replacement(
        &self,
        key: KittyImageKey,
        options: &ImageOptions,
        unicode_placeholder: bool,
    ) -> Result<PreparedKittyImage, PreviewError> {
        let placement = KittyPlacement::try_new(options.bounds.max_width.get(), self.rows())
            .map_err(PreviewError::TerminalImage)?;
        let request = KittyTransmitRequest {
            key,
            placement,
            source: KittyImageSource::Encoded(self.rendered.png()),
            unicode_placeholder,
        };
        prepare_kitty_replace(request, &options.limits).map_err(PreviewError::TerminalImage)
    }
}

#[derive(Default)]
struct PageCache {
    entries: HashMap<[u8; 32], Arc<RenderedPage>>,
    order: VecDeque<[u8; 32]>,
}

impl PageCache {
    fn get(&self, key: &[u8; 32]) -> Option<Arc<RenderedPage>> {
        self.entries.get(key).cloned()
    }

    fn insert(&mut self, key: [u8; 32], page: Arc<RenderedPage>) {
        if self.entries.insert(key, page).is_none() {
            self.order.push_back(key);
        }
        while self.entries.len() > CACHE_CAPACITY {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            self.entries.remove(&oldest);
        }
    }
}

/// Counters for preview work. They make cache hits and draw-path purity
/// observable without touching Typst internals.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PreviewStats {
    /// Compile runs initiated by this preview.
    pub compiles: usize,
    /// Compile runs that reused the retained Typst world.
    pub world_reuses: usize,
    /// Comemo evictions after compile runs.
    pub evictions: usize,
    /// Pages rasterized.
    pub rasters: usize,
    /// Page requests served from the raster cache.
    pub raster_cache_hits: usize,
    /// Incremental refreshes skipped because source and appearance were unchanged.
    pub skipped_refreshes: usize,
}

/// Result metadata for one [`Preview::refresh`].
#[derive(Debug, Clone)]
pub struct PreviewReport {
    /// Whether this refresh produced a new document.
    pub compiled: bool,
    /// Pages in the last good document.
    pub page_count: usize,
    /// Selected page index.
    pub page_index: usize,
    /// Diagnostics from this compile, or retained diagnostics after a failure.
    pub diagnostics: Vec<Diagnostic>,
    /// Prepared current page, which may be the last good page after an error.
    pub image: Option<PreparedPage>,
}

/// A Typst document preview with page navigation and a bounded raster cache.
pub struct Preview {
    compiler: Compiler,
    source: String,
    theme: Theme,
    no_color: bool,
    raster: RasterOptions,
    image: ImageOptions,
    document: Option<CompiledDocument>,
    diagnostics: Vec<Diagnostic>,
    page_index: usize,
    cache: PageCache,
    last_prepared: Option<PreparedPage>,
    last_attempt: Option<[u8; 32]>,
    stats: PreviewStats,
}

impl Preview {
    /// Creates a preview. The source starts empty until [`set_source`](Self::set_source).
    #[must_use]
    pub fn new(options: PreviewOptions) -> Self {
        Self {
            compiler: Compiler::new(options.compiler),
            source: String::new(),
            theme: options.theme,
            no_color: options.no_color,
            raster: options.raster,
            image: options.image,
            document: None,
            diagnostics: Vec::new(),
            page_index: 0,
            cache: PageCache::default(),
            last_prepared: None,
            last_attempt: None,
            stats: PreviewStats::default(),
        }
    }

    /// Replaces the Typst source. The next refresh compiles it.
    pub fn set_source(&mut self, source: impl Into<String>) {
        self.source = source.into();
    }

    /// Current Typst source.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Replaces theme tokens.
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    /// Sets the no-colour policy. The application shell resolves `NO_COLOR`
    /// (or an equivalent capability) and passes the fact here.
    pub fn set_no_color(&mut self, no_color: bool) {
        self.no_color = no_color;
    }

    /// Replaces raster settings. The cache key includes these values, so old
    /// rasters are never returned for new settings.
    pub fn set_raster_options(&mut self, raster: RasterOptions) {
        self.raster = raster;
    }

    /// Replaces terminal protocol, bounds, and limits.
    pub fn set_image_options(&mut self, image: ImageOptions) {
        self.image = image;
    }

    /// Compiles the current source, then prepares the selected page.
    ///
    /// A compile failure keeps the last good document and image. A raster or
    /// preparation failure keeps the last good prepared image and returns the
    /// typed error.
    pub fn refresh(&mut self) -> Result<PreviewReport, PreviewError> {
        self.refresh_inner(true)?
            .ok_or(PreviewError::NoPreparedPage)
    }

    /// Compiles only when the source or theme/no-colour/page appearance changed.
    ///
    /// Returns `None` when the previous attempt already compiled the same
    /// source and appearance, including a failed attempt whose diagnostics and
    /// last good page are still retained. Application shells call this from
    /// their own reload adapter so a filesystem poll does not force a compile.
    pub fn refresh_if_changed(&mut self) -> Result<Option<PreviewReport>, PreviewError> {
        self.refresh_inner(false)
    }

    /// Whether [`refresh_if_changed`](Self::refresh_if_changed) would compile.
    #[must_use]
    pub fn needs_refresh(&self) -> bool {
        self.last_attempt != Some(self.refresh_key())
    }

    fn refresh_inner(&mut self, force: bool) -> Result<Option<PreviewReport>, PreviewError> {
        let key = self.refresh_key();
        if !force && self.last_attempt == Some(key) {
            self.stats.skipped_refreshes = self.stats.skipped_refreshes.saturating_add(1);
            return Ok(None);
        }
        self.last_attempt = Some(key);
        let reused_world = self.compiler.compile_count() > 0;
        let output = self
            .compiler
            .compile_with_appearance(&self.source, self.appearance());
        self.stats.compiles = self.stats.compiles.saturating_add(1);
        if reused_world {
            self.stats.world_reuses = self.stats.world_reuses.saturating_add(1);
        }
        self.stats.evictions = self.compiler.evictions();
        self.diagnostics = output.diagnostics;
        if let Some(document) = output.document {
            let page_count = document.page_count();
            self.document = Some(document);
            self.page_index = self.page_index.min(page_count.saturating_sub(1));
            let image = self.prepare()?;
            return Ok(Some(PreviewReport {
                compiled: true,
                page_count: self.page_count(),
                page_index: self.page_index,
                diagnostics: self.diagnostics.clone(),
                image,
            }));
        }
        Ok(Some(PreviewReport {
            compiled: false,
            page_count: self.page_count(),
            page_index: self.page_index,
            diagnostics: self.diagnostics.clone(),
            image: self.last_prepared.clone(),
        }))
    }

    fn refresh_key(&self) -> [u8; 32] {
        let wrapper = self.appearance().wrapper();
        let mut hasher = Hasher::new();
        hasher.update(self.source.as_bytes());
        hasher.update(wrapper.as_bytes());
        *hasher.finalize().as_bytes()
    }

    /// Rasterizes and prepares the selected page if needed.
    ///
    /// Compilation is never triggered here.
    pub fn prepare(&mut self) -> Result<Option<PreparedPage>, PreviewError> {
        let Some(document) = self.document.clone() else {
            return Ok(self.last_prepared.clone());
        };
        let page_count = document.page_count();
        if self.page_index >= page_count {
            return Err(PreviewError::PageOutOfRange {
                index: self.page_index,
                page_count,
            });
        }
        let key = page_cache_key(&document, &self.raster, self.page_index);
        let (rendered, cache_hit) = match self.cache.get(&key) {
            Some(rendered) => (rendered, true),
            None => {
                let rendered = Arc::new(document.render_page(self.page_index, &self.raster)?);
                (rendered, false)
            }
        };
        if cache_hit {
            self.stats.raster_cache_hits = self.stats.raster_cache_hits.saturating_add(1);
        } else {
            self.stats.rasters = self.stats.rasters.saturating_add(1);
            self.cache.insert(key, Arc::clone(&rendered));
        }
        let prepared = PreparedPage::prepare_shared(rendered, &self.image)?;
        self.last_prepared = Some(prepared.clone());
        Ok(Some(prepared))
    }

    /// Advances one page, clamped to the last page.
    pub fn next_page(&mut self) -> Result<Option<PreparedPage>, PreviewError> {
        let page_count = self.page_count();
        if page_count == 0 {
            return Ok(None);
        }
        self.page_index = self
            .page_index
            .saturating_add(1)
            .min(page_count.saturating_sub(1));
        self.prepare()
    }

    /// Moves back one page, clamped to the first page.
    pub fn previous_page(&mut self) -> Result<Option<PreparedPage>, PreviewError> {
        if self.page_count() == 0 {
            return Ok(None);
        }
        self.page_index = self.page_index.saturating_sub(1);
        self.prepare()
    }

    /// Selects an explicit page and prepares it.
    pub fn set_page(&mut self, index: usize) -> Result<Option<PreparedPage>, PreviewError> {
        let page_count = self.page_count();
        if index >= page_count {
            return Err(PreviewError::PageOutOfRange { index, page_count });
        }
        self.page_index = index;
        self.prepare()
    }

    /// Number of pages in the last good document.
    #[must_use]
    pub fn page_count(&self) -> usize {
        self.document
            .as_ref()
            .map_or(0, CompiledDocument::page_count)
    }

    /// Selected zero-based page index.
    #[must_use]
    pub const fn page_index(&self) -> usize {
        self.page_index
    }

    /// Last good document, if one has compiled.
    #[must_use]
    pub fn document(&self) -> Option<&CompiledDocument> {
        self.document.as_ref()
    }

    /// Diagnostics from the latest compile.
    #[must_use]
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// The most recently prepared page.
    #[must_use]
    pub fn prepared(&self) -> Option<&PreparedPage> {
        self.last_prepared.as_ref()
    }

    /// Counters for compiles, rasters, and cache hits.
    #[must_use]
    pub const fn stats(&self) -> PreviewStats {
        self.stats
    }

    /// Embedded font faces retained by the compiler world.
    #[must_use]
    pub fn font_count(&self) -> usize {
        self.compiler.font_count()
    }

    /// Root-relative files the last compile attempted to load, sorted.
    ///
    /// Failed loads are included so a missing include becoming available can
    /// trigger a reload.
    #[must_use]
    pub fn loaded_files(&self) -> Vec<String> {
        self.compiler.loaded_files()
    }

    /// Captures source-file stamps for the last compile's include graph.
    ///
    /// Returns `Ok(None)` when no caller-supplied root is configured. The
    /// application compares snapshots with [`SourceSnapshot::changed_files`]
    /// and calls [`refresh_if_changed`](Self::refresh_if_changed) only when a
    /// file changed.
    pub fn source_snapshot(&self) -> Result<Option<SourceSnapshot>, WatchError> {
        let Some(root) = self.compiler.root() else {
            return Ok(None);
        };
        SourceSnapshot::capture(root, &self.compiler.loaded_files()).map(Some)
    }

    /// Writes the prepared image bytes to an application-owned writer.
    pub fn write_image(
        &self,
        writer: &mut impl std::io::Write,
    ) -> Result<TerminalImageWriteOutcome, PreviewError> {
        let prepared = self
            .last_prepared
            .as_ref()
            .ok_or(PreviewError::NoPreparedPage)?;
        prepared.write_to_checked(writer)
    }

    /// Prepares a Kitty delete/re-place for the current prepared page.
    ///
    /// Reuse one caller-owned key across page changes and refreshes. Outside
    /// Kitty, call [`write_image`](Self::write_image) with the supplied
    /// protocol facts instead.
    pub fn prepare_kitty_replacement(
        &self,
        key: KittyImageKey,
        unicode_placeholder: bool,
    ) -> Result<PreparedKittyImage, PreviewError> {
        let prepared = self
            .last_prepared
            .as_ref()
            .ok_or(PreviewError::NoPreparedPage)?;
        prepared.prepare_kitty_replacement(key, &self.image, unicode_placeholder)
    }

    /// Writes a checked Kitty delete/re-place for the current prepared page.
    pub fn write_kitty_replacement(
        &self,
        writer: &mut impl std::io::Write,
        key: KittyImageKey,
        unicode_placeholder: bool,
    ) -> Result<TerminalImageWriteOutcome, PreviewError> {
        let prepared = self.prepare_kitty_replacement(key, unicode_placeholder)?;
        write_prepared_kitty_image(writer, &prepared).map_err(PreviewError::ImageWrite)
    }

    /// Writes bounded Kitty image cleanup for caller-owned keys.
    pub fn write_kitty_cleanup(
        &self,
        writer: &mut impl std::io::Write,
        keys: &[KittyImageKey],
    ) -> Result<TerminalImageWriteOutcome, PreviewError> {
        let prepared =
            prepare_kitty_cleanup(keys, &self.image.limits).map_err(PreviewError::TerminalImage)?;
        write_prepared_kitty_image(writer, &prepared).map_err(PreviewError::ImageWrite)
    }

    /// Paints cached status and diagnostics into a ratatui buffer.
    ///
    /// This is deliberately `&self`: it cannot compile, raster, or mutate the
    /// cache.
    pub fn paint(&self, area: Rect, buffer: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let status = self.status_line();
        buffer.set_stringn(
            area.x,
            area.y,
            &status,
            usize::from(area.width),
            Style::default().add_modifier(Modifier::BOLD),
        );
        let mut row = area.y.saturating_add(1);
        let bottom = area.y.saturating_add(area.height);
        for diagnostic in &self.diagnostics {
            if row >= bottom {
                break;
            }
            let prefix = match diagnostic.severity {
                DiagnosticSeverity::Error => "error: ",
                DiagnosticSeverity::Warning => "warning: ",
            };
            let location = diagnostic
                .location
                .as_ref()
                .map_or_else(String::new, |location| {
                    format!("{}:{}:{}: ", location.file, location.line, location.column)
                });
            let text = format!("{location}{prefix}{}", diagnostic.message);
            buffer.set_stringn(
                area.x,
                row,
                &text,
                usize::from(area.width),
                Style::default(),
            );
            row = row.saturating_add(1);
        }
    }

    fn appearance(&self) -> CompileAppearance {
        CompileAppearance {
            theme: self.theme,
            no_color: self.no_color,
            page_mode: PageMode::Document,
        }
    }

    fn status_line(&self) -> String {
        let has_error = self
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error);
        if self.page_count() == 0 {
            if has_error {
                return "typst: no page (compile error)".to_string();
            }
            return "typst: no compiled page".to_string();
        }
        let page = format!(
            "page {}/{}",
            self.page_index.saturating_add(1),
            self.page_count()
        );
        if has_error {
            return format!("typst: {page} (compile error; last good page kept)");
        }
        match &self.last_prepared {
            Some(prepared) => format!(
                "typst: {page} {}x{} px via {}",
                prepared.rendered().width(),
                prepared.rendered().height(),
                protocol_label(self.image.protocol)
            ),
            None => format!("typst: {page}"),
        }
    }
}

/// A ratatui widget that paints [`Preview`] status and diagnostics.
pub struct PreviewWidget<'a> {
    preview: &'a Preview,
}

impl<'a> PreviewWidget<'a> {
    /// Wraps a preview for widget rendering.
    #[must_use]
    pub const fn new(preview: &'a Preview) -> Self {
        Self { preview }
    }
}

impl Widget for PreviewWidget<'_> {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        self.preview.paint(area, buffer);
    }
}

fn page_cache_key(
    document: &CompiledDocument,
    raster: &RasterOptions,
    page_index: usize,
) -> [u8; 32] {
    let mut hasher = Hasher::new();
    hasher.update(&document.document_hash());
    hasher.update(&document.source_hash());
    hasher.update(&document.appearance_hash());
    hasher.update(&raster.pixel_per_pt.to_le_bytes());
    hasher.update(&raster.max_width.to_le_bytes());
    hasher.update(&raster.max_height.to_le_bytes());
    hasher.update(&raster.max_pixels.to_le_bytes());
    hasher.update(&u64::try_from(page_index).unwrap_or(u64::MAX).to_le_bytes());
    *hasher.finalize().as_bytes()
}

const fn protocol_label(protocol: ImageProtocol) -> &'static str {
    match protocol {
        ImageProtocol::Kitty => "kitty",
        ImageProtocol::Iterm2 => "iterm2",
        ImageProtocol::Sixel => "sixel",
        ImageProtocol::None => "text placeholder",
    }
}
