//! In-process Typst compilation and page rasterization.
//!
//! Typst source is a programming language, so this adapter is deliberately
//! small and caller-owned: files are served only from an optional root, package
//! downloads are disabled, and the current date is injectable. The Typst CLI is
//! never spawned.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, mpsc};

use blake3::Hasher;
use typst::diag::{
    FileError, FileResult, PackageError, Severity as TypstSeverity, SourceDiagnostic, Warned,
};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{DiagSpan, FileId, RootedPath, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::{LazyHash, Scalar};
use typst::{Library, LibraryExt, World, WorldExt};
use typst_kit::files::{FileLoader, FileStore};
use typst_kit::fonts::{self, FontStore};
use typst_layout::{Page, PagedDocument};

use crate::theme::Theme;

const MAIN_FILE: &str = "__rats_typst_preview_main__.typ";
const USER_FILE: &str = "__rats_typst_preview_user__.typ";
const DEFAULT_PIXEL_PER_POINT: f64 = 2.0;
const DEFAULT_MAX_RASTER_WIDTH: u32 = 4_096;
const DEFAULT_MAX_RASTER_HEIGHT: u32 = 4_096;
const DEFAULT_MAX_RASTER_PIXELS: u64 = 16_777_216;
const MAX_WATCHED_FILES_PER_COMPILE: usize = 4_096;

/// Severity of one Typst diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DiagnosticSeverity {
    /// A fatal compile error.
    Error,
    /// A non-fatal warning.
    Warning,
}

/// Source location attached to a diagnostic when Typst reports one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticLocation {
    /// Display name of the file. The caller's source is `source.typ`; generated
    /// theme rules are `prelude.typ`; includes use their project-relative path.
    pub file: String,
    /// One-based line number.
    pub line: usize,
    /// One-based column number in characters.
    pub column: usize,
    /// Byte range inside `file`.
    pub byte_range: std::ops::Range<usize>,
}

/// A content-free Typst diagnostic safe to retain and display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Error or warning.
    pub severity: DiagnosticSeverity,
    /// Typst's message.
    pub message: String,
    /// Additional hints from Typst.
    pub hints: Vec<String>,
    /// Optional source location.
    pub location: Option<DiagnosticLocation>,
}

impl Diagnostic {
    fn from_typst(world: &PreviewWorld, diagnostic: SourceDiagnostic) -> Self {
        let location = diagnostic_location(world, &diagnostic.span);
        let hints = diagnostic
            .hints
            .iter()
            .map(|hint| hint.v.to_string())
            .collect();
        Self {
            severity: match diagnostic.severity {
                TypstSeverity::Error => DiagnosticSeverity::Error,
                TypstSeverity::Warning => DiagnosticSeverity::Warning,
            },
            message: diagnostic.message.to_string(),
            hints,
            location,
        }
    }
}

fn diagnostic_location(world: &PreviewWorld, span: &DiagSpan) -> Option<DiagnosticLocation> {
    let id = span.id()?;
    let source = world.source(id).ok()?;
    let byte_range = world.range(*span)?;
    let (line, column) = source.lines().byte_to_line_column(byte_range.start)?;
    Some(DiagnosticLocation {
        file: world.display_name(id),
        line: line.saturating_add(1),
        column: column.saturating_add(1),
        byte_range,
    })
}

/// How pages are sized during compilation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PageMode {
    /// Typst's ordinary page size (A4 by default).
    #[default]
    Document,
    /// Size each page to its content. Used by markdown fences.
    Auto,
}

/// Theme and page choices for one compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CompileAppearance {
    /// Theme tokens to inject before the caller's source.
    pub theme: Theme,
    /// Replace chromatic tokens with the documented monochrome recipe.
    pub no_color: bool,
    /// Page sizing mode.
    pub page_mode: PageMode,
}

impl CompileAppearance {
    pub(crate) fn wrapper(self) -> String {
        let mut wrapper = self
            .theme
            .prelude(self.no_color, self.page_mode == PageMode::Auto);
        wrapper.push_str("#include \"/");
        wrapper.push_str(USER_FILE);
        wrapper.push_str("\"\n");
        wrapper
    }
}

/// Construction options for a [`Compiler`].
#[derive(Debug, Clone, Default)]
pub struct CompilerOptions {
    /// Optional root directory for `#read`, `#include`, and `#image`.
    ///
    /// Package roots always fail closed. Without a root, every file access
    /// fails closed.
    pub root: Option<PathBuf>,
    /// Fixed date returned by `datetime.today()`.
    pub today: Option<Datetime>,
}

impl CompilerOptions {
    /// Creates options with no file root and no fixed date.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the caller-supplied file root.
    #[must_use]
    pub fn with_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.root = Some(root.into());
        self
    }

    /// Sets the fixed date used by `datetime.today()`.
    #[must_use]
    pub fn with_today(mut self, today: Datetime) -> Self {
        self.today = Some(today);
        self
    }
}

/// Serves project files from one canonical root and rejects package roots.
struct RootLoader {
    root: Option<PathBuf>,
    watched_tx: mpsc::SyncSender<String>,
}

impl RootLoader {
    fn new(root: Option<PathBuf>, watched_tx: mpsc::SyncSender<String>) -> Self {
        Self { root, watched_tx }
    }
}

impl FileLoader for RootLoader {
    fn load(&self, id: FileId) -> FileResult<Bytes> {
        match id.root() {
            VirtualRoot::Project => {}
            VirtualRoot::Package(spec) => {
                return Err(FileError::Package(PackageError::NotFound(spec.clone())));
            }
        }
        let Some(root) = &self.root else {
            return Err(FileError::NotFound(id.vpath().get_without_slash().into()));
        };
        let path = id
            .vpath()
            .realize(root)
            .map_err(|error| FileError::from(error))?;
        let watched = watch_path(root, &path);
        let canonical = match path.canonicalize() {
            Ok(canonical) => canonical,
            Err(error) => {
                if let Some(watched) = watched {
                    self.record_watched(&watched);
                }
                return Err(FileError::from_io(error, &path));
            }
        };
        if !canonical.starts_with(root) {
            return Err(FileError::AccessDenied);
        }
        if canonical.is_dir() {
            return Err(FileError::IsDirectory);
        }
        if let Some(watched) = watched {
            self.record_watched(&watched);
        }
        std::fs::read(&canonical)
            .map(Bytes::new)
            .map_err(|error| FileError::from_io(error, &canonical))
    }
}

impl RootLoader {
    fn record_watched(&self, path: &str) {
        let _ = self.watched_tx.try_send(path.to_string());
    }
}

fn watch_path(root: &Path, path: &Path) -> Option<String> {
    let relative = path.strip_prefix(root).ok()?;
    if relative.components().any(|component| {
        matches!(
            component,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        )
    }) {
        return None;
    }
    Some(relative.to_string_lossy().replace('\\', "/"))
}

/// A retained Typst world. The font store and library survive across compiles.
struct PreviewWorld {
    library: LazyHash<Library>,
    fonts: Arc<FontStore>,
    files: FileStore<RootLoader>,
    main: FileId,
    user: FileId,
    main_source: typst::syntax::Source,
    user_source: typst::syntax::Source,
    today: Option<Datetime>,
    root: Option<PathBuf>,
}

impl PreviewWorld {
    fn new(
        fonts: Arc<FontStore>,
        root: Option<PathBuf>,
        today: Option<Datetime>,
        watched_tx: mpsc::SyncSender<String>,
    ) -> Self {
        let main = intern_project_file(MAIN_FILE);
        let user = intern_project_file(USER_FILE);
        let root = root.map(|root| root.canonicalize().unwrap_or(root));
        Self {
            library: LazyHash::new(Library::default()),
            fonts,
            files: FileStore::new(RootLoader::new(root.clone(), watched_tx)),
            main,
            user,
            main_source: typst::syntax::Source::new(main, String::new()),
            user_source: typst::syntax::Source::new(user, String::new()),
            today,
            root,
        }
    }

    fn set_sources(&mut self, wrapper: &str, user: &str) {
        self.main_source.replace(wrapper);
        self.user_source.replace(user);
    }

    fn reset_files(&mut self) {
        self.files.reset();
    }

    fn root(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    fn display_name(&self, id: FileId) -> String {
        if id == self.main {
            "prelude.typ".to_string()
        } else if id == self.user {
            "source.typ".to_string()
        } else {
            id.vpath().get_without_slash().to_string()
        }
    }
}

impl World for PreviewWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        self.fonts.book()
    }

    fn main(&self) -> FileId {
        self.main
    }

    fn source(&self, id: FileId) -> FileResult<typst::syntax::Source> {
        if id == self.main {
            Ok(self.main_source.clone())
        } else if id == self.user {
            Ok(self.user_source.clone())
        } else {
            self.files.source(id)
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.main {
            Ok(Bytes::from_string(self.main_source.clone()))
        } else if id == self.user {
            Ok(Bytes::from_string(self.user_source.clone()))
        } else {
            self.files.file(id)
        }
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.font(index)
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        self.today
    }
}

fn intern_project_file(path: &str) -> FileId {
    let vpath = VirtualPath::new(path).expect("static virtual path must be valid");
    RootedPath::new(VirtualRoot::Project, vpath).intern()
}

/// Raster settings for one Typst page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RasterOptions {
    /// Pixels per typographic point. Typst's own default is 2.0.
    pub pixel_per_pt: f64,
    /// Maximum rendered width in pixels.
    pub max_width: u32,
    /// Maximum rendered height in pixels.
    pub max_height: u32,
    /// Maximum rendered pixel area.
    pub max_pixels: u64,
}

impl Default for RasterOptions {
    fn default() -> Self {
        Self {
            pixel_per_pt: DEFAULT_PIXEL_PER_POINT,
            max_width: DEFAULT_MAX_RASTER_WIDTH,
            max_height: DEFAULT_MAX_RASTER_HEIGHT,
            max_pixels: DEFAULT_MAX_RASTER_PIXELS,
        }
    }
}

impl RasterOptions {
    fn validate(self) -> Result<(), PreviewError> {
        if !self.pixel_per_pt.is_finite()
            || self.pixel_per_pt <= 0.0
            || self.max_width == 0
            || self.max_height == 0
            || self.max_pixels == 0
        {
            return Err(PreviewError::InvalidRasterOptions);
        }
        Ok(())
    }

    fn expected_pixels(self, width_pt: f64, height_pt: f64) -> Option<(u32, u32)> {
        if !width_pt.is_finite() || !height_pt.is_finite() {
            return None;
        }
        let width = (self.pixel_per_pt * width_pt).round().max(1.0);
        let height = (self.pixel_per_pt * height_pt).round().max(1.0);
        if width > f64::from(self.max_width) || height > f64::from(self.max_height) {
            return None;
        }
        let width = u32::try_from(width as u64).ok()?;
        let height = u32::try_from(height as u64).ok()?;
        let pixels = u64::from(width).checked_mul(u64::from(height))?;
        if pixels > self.max_pixels {
            return None;
        }
        Some((width, height))
    }
}

/// Physical page dimensions in Typst points (1/72 inch).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSize {
    /// Width in points.
    pub width_pt: f64,
    /// Height in points.
    pub height_pt: f64,
}

/// One rasterized page, encoded as PNG.
#[derive(Debug, Clone)]
pub struct RenderedPage {
    page_index: usize,
    width: u32,
    height: u32,
    png: Vec<u8>,
    content_hash: [u8; 32],
}

impl RenderedPage {
    /// Zero-based page index.
    #[must_use]
    pub const fn page_index(&self) -> usize {
        self.page_index
    }

    /// Rendered width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Rendered height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Encoded PNG bytes. `rat-image` requires an encoded format.
    #[must_use]
    pub fn png(&self) -> &[u8] {
        &self.png
    }

    /// Blake3 hash of the encoded PNG and its dimensions.
    #[must_use]
    pub const fn content_hash(&self) -> [u8; 32] {
        self.content_hash
    }

    /// Lowercase hexadecimal content hash.
    #[must_use]
    pub fn content_hash_hex(&self) -> String {
        blake3::Hash::from(self.content_hash).to_hex().to_string()
    }
}

/// A successfully compiled Typst document.
#[derive(Debug, Clone)]
pub struct CompiledDocument {
    document: PagedDocument,
    source_hash: [u8; 32],
    appearance_hash: [u8; 32],
    document_hash: [u8; 32],
}

impl CompiledDocument {
    /// Number of pages.
    #[must_use]
    pub fn page_count(&self) -> usize {
        self.document.pages().len()
    }

    /// Dimensions of one page.
    #[must_use]
    pub fn page_size(&self, index: usize) -> Option<PageSize> {
        let page = self.document.pages().get(index)?;
        page_size(page)
    }

    /// Rasterizes one page with explicit resource limits.
    pub fn render_page(
        &self,
        index: usize,
        options: &RasterOptions,
    ) -> Result<RenderedPage, PreviewError> {
        options.validate()?;
        let page = self
            .document
            .pages()
            .get(index)
            .ok_or(PreviewError::PageOutOfRange {
                index,
                page_count: self.page_count(),
            })?;
        let size = page_size(page).ok_or(PreviewError::InvalidRasterOptions)?;
        let expected = options
            .expected_pixels(size.width_pt, size.height_pt)
            .ok_or(PreviewError::RasterExceedsLimits {
                max_width: options.max_width,
                max_height: options.max_height,
                max_pixels: options.max_pixels,
            })?;
        let render_options = typst_render::RenderOptions {
            pixel_per_pt: Scalar::new(options.pixel_per_pt),
            render_bleed: false,
        };
        let pixmap = typst_render::render(page, &render_options);
        if pixmap.width() != expected.0 || pixmap.height() != expected.1 {
            return Err(PreviewError::InvalidRasterOptions);
        }
        let png = pixmap
            .encode_png()
            .map_err(|error| PreviewError::Png(error.to_string()))?;
        let content_hash = raster_hash(&png, pixmap.width(), pixmap.height());
        Ok(RenderedPage {
            page_index: index,
            width: pixmap.width(),
            height: pixmap.height(),
            png,
            content_hash,
        })
    }

    pub(crate) fn source_hash(&self) -> [u8; 32] {
        self.source_hash
    }

    pub(crate) fn appearance_hash(&self) -> [u8; 32] {
        self.appearance_hash
    }

    pub(crate) fn document_hash(&self) -> [u8; 32] {
        self.document_hash
    }
}

/// Adapts [`blake3::Hasher`] to [`std::hash::Hasher`] so the compiled
/// document's own `Hash` implementation keys the raster cache.
struct Blake3State(blake3::Hasher);

impl std::hash::Hasher for Blake3State {
    fn finish(&self) -> u64 {
        0
    }

    fn write(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }
}

fn document_content_hash(document: &PagedDocument) -> [u8; 32] {
    use std::hash::Hash as _;
    let mut state = Blake3State(blake3::Hasher::new());
    document.hash(&mut state);
    *state.0.finalize().as_bytes()
}

fn page_size(page: &Page) -> Option<PageSize> {
    let size = page.frame.size();
    let width_pt = size.x.to_pt();
    let height_pt = size.y.to_pt();
    if !width_pt.is_finite() || !height_pt.is_finite() {
        return None;
    }
    Some(PageSize {
        width_pt,
        height_pt,
    })
}

fn raster_hash(png: &[u8], width: u32, height: u32) -> [u8; 32] {
    let mut hasher = Hasher::new();
    hasher.update(&width.to_le_bytes());
    hasher.update(&height.to_le_bytes());
    hasher.update(png);
    *hasher.finalize().as_bytes()
}

/// Result of one compile. A failed compile keeps no document; callers such as
/// [`crate::Preview`] retain the last good one.
#[derive(Debug, Clone)]
pub struct CompileOutput {
    /// The compiled document, or `None` when Typst returned fatal errors.
    pub document: Option<CompiledDocument>,
    /// Errors and warnings, errors first.
    pub diagnostics: Vec<Diagnostic>,
}

impl CompileOutput {
    /// Whether compilation produced a document.
    #[must_use]
    pub const fn is_ok(&self) -> bool {
        self.document.is_some()
    }

    /// Number of pages in the produced document, or zero on failure.
    #[must_use]
    pub fn page_count(&self) -> usize {
        self.document
            .as_ref()
            .map_or(0, CompiledDocument::page_count)
    }

    /// Whether any diagnostic is an error.
    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
    }
}

/// A reusable in-process Typst compiler.
///
/// The world, font book, and library are retained between [`compile`](Self::compile)
/// calls. Comemo's global memo table is evicted after every run so edits cannot
/// be served from stale compiler state.
pub struct Compiler {
    world: PreviewWorld,
    watched_rx: mpsc::Receiver<String>,
    loaded_files: Vec<String>,
    compile_count: usize,
    evictions: usize,
}

impl Compiler {
    /// Creates a compiler with embedded fonts and caller-supplied file policy.
    #[must_use]
    pub fn new(options: CompilerOptions) -> Self {
        let mut fonts = FontStore::new();
        fonts.extend(fonts::embedded());
        let (watched_tx, watched_rx) = mpsc::sync_channel(MAX_WATCHED_FILES_PER_COMPILE);
        let world = PreviewWorld::new(Arc::new(fonts), options.root, options.today, watched_tx);
        Self {
            world,
            watched_rx,
            loaded_files: Vec::new(),
            compile_count: 0,
            evictions: 0,
        }
    }

    /// Compiles with the default appearance (no theme, document pages).
    pub fn compile(&mut self, source: &str) -> CompileOutput {
        self.compile_with_appearance(source, CompileAppearance::default())
    }

    /// Compiles with theme, no-colour, and page-placement choices.
    pub fn compile_with_appearance(
        &mut self,
        source: &str,
        appearance: CompileAppearance,
    ) -> CompileOutput {
        let wrapper = appearance.wrapper();
        self.world.set_sources(&wrapper, source);
        self.world.reset_files();
        while self.watched_rx.try_recv().is_ok() {}
        self.loaded_files.clear();
        let warned = typst::compile::<PagedDocument>(&self.world);
        let mut seen = BTreeSet::new();
        while let Ok(path) = self.watched_rx.try_recv() {
            seen.insert(path);
        }
        self.loaded_files = seen.into_iter().collect();
        typst::comemo::evict(0);
        self.evictions = self.evictions.saturating_add(1);
        self.compile_count = self.compile_count.saturating_add(1);
        let Warned { output, warnings } = warned;
        let mut diagnostics = Vec::new();
        let document = match output {
            Ok(document) => {
                diagnostics.extend(
                    warnings
                        .into_iter()
                        .map(|warning| Diagnostic::from_typst(&self.world, warning)),
                );
                Some(CompiledDocument {
                    document_hash: document_content_hash(&document),
                    document,
                    source_hash: *blake3::hash(source.as_bytes()).as_bytes(),
                    appearance_hash: *blake3::hash(wrapper.as_bytes()).as_bytes(),
                })
            }
            Err(errors) => {
                diagnostics.extend(
                    errors
                        .into_iter()
                        .map(|error| Diagnostic::from_typst(&self.world, error)),
                );
                diagnostics.extend(
                    warnings
                        .into_iter()
                        .map(|warning| Diagnostic::from_typst(&self.world, warning)),
                );
                None
            }
        };
        diagnostics.sort_by_key(|diagnostic| diagnostic.severity);
        CompileOutput {
            document,
            diagnostics,
        }
    }

    /// Number of compile runs performed by this compiler.
    #[must_use]
    pub const fn compile_count(&self) -> usize {
        self.compile_count
    }

    /// Number of comemo evictions performed after compile runs.
    #[must_use]
    pub const fn evictions(&self) -> usize {
        self.evictions
    }

    /// Caller-supplied file root, canonicalized when it existed.
    #[must_use]
    pub fn root(&self) -> Option<&Path> {
        self.world.root()
    }

    /// Root-relative files the last compile attempted to load, sorted.
    ///
    /// Failed loads are included so a missing include becoming available can
    /// trigger a reload.
    #[must_use]
    pub fn loaded_files(&self) -> Vec<String> {
        self.loaded_files.clone()
    }

    /// Number of embedded font faces retained by the shared font book.
    #[must_use]
    pub fn font_count(&self) -> usize {
        self.world
            .fonts
            .book()
            .families()
            .map(|(_, indices)| indices.count())
            .sum()
    }
}

/// Errors from rasterization or terminal-image preparation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewError {
    /// Raster settings are non-finite, zero, or otherwise unusable.
    InvalidRasterOptions,
    /// The page would rasterize beyond the configured pixel bounds.
    RasterExceedsLimits {
        /// Maximum admitted width.
        max_width: u32,
        /// Maximum admitted height.
        max_height: u32,
        /// Maximum admitted pixel area.
        max_pixels: u64,
    },
    /// The requested page index does not exist.
    PageOutOfRange {
        /// Requested index.
        index: usize,
        /// Available pages.
        page_count: usize,
    },
    /// PNG encoding failed.
    Png(String),
    /// `rat-image` rejected the encoded page.
    TerminalImage(rat_image::TerminalImageError),
    /// No page has been prepared yet.
    NoPreparedPage,
    /// Writing prepared terminal bytes failed.
    ImageWrite(rat_image::TerminalImageWriteError),
}

impl std::fmt::Display for PreviewError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidRasterOptions => formatter.write_str("invalid Typst raster options"),
            Self::RasterExceedsLimits {
                max_width,
                max_height,
                max_pixels,
            } => write!(
                formatter,
                "Typst page exceeds raster limits ({max_width}x{max_height}, {max_pixels} pixels)"
            ),
            Self::PageOutOfRange { index, page_count } => {
                write!(
                    formatter,
                    "Typst page {index} out of range (0..{page_count})"
                )
            }
            Self::Png(error) => write!(formatter, "Typst PNG encoding failed: {error}"),
            Self::TerminalImage(error) => write!(formatter, "terminal image rejected: {error:?}"),
            Self::NoPreparedPage => formatter.write_str("no Typst page has been prepared"),
            Self::ImageWrite(error) => write!(formatter, "terminal image write failed: {error:?}"),
        }
    }
}

impl std::error::Error for PreviewError {}
