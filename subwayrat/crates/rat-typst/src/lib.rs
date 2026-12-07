//! Typst export support for ratatui widgets.
//!
//! This crate vendors the core `ratatypst` idea into subwayrat: render normal
//! ratatui widgets into a buffer, then serialize that buffer as a standalone
//! Typst document for screenshots, docs, and visual snapshot tests.

mod backend;
#[cfg(feature = "compiler")]
mod compile;
mod export;
#[cfg(feature = "compiler")]
mod preview;
#[cfg(feature = "compiler")]
mod theme;
#[cfg(feature = "compiler")]
mod watch;

pub use export::{
    DEFAULT_CELL_HEIGHT_EM, DEFAULT_CELL_WIDTH_EM, DEFAULT_FONT_FAMILY, DEFAULT_FONT_SIZE_PT,
    DEFAULT_PAGE_MARGIN_PT, PositiveTypstPoints, TypstEm, TypstPoints, render_to_typst,
    render_to_typst_with,
};

#[cfg(feature = "compiler")]
pub use compile::{
    CompileAppearance, CompileOutput, CompiledDocument, Compiler, CompilerOptions, Diagnostic,
    DiagnosticLocation, DiagnosticSeverity, PageMode, PageSize, PreviewError, RasterOptions,
    RenderedPage,
};
#[cfg(feature = "compiler")]
pub use preview::{
    ImageOptions, PreparedPage, Preview, PreviewOptions, PreviewReport, PreviewStats, PreviewWidget,
};
#[cfg(feature = "compiler")]
pub use rat_image::{
    ImageProtocol, KittyCommandKind, KittyImageKey, PreparedKittyImage, TerminalCellHeight,
    TerminalCellWidth, TerminalImageBounds, TerminalImageLimits,
};
#[cfg(feature = "compiler")]
pub use theme::{Rgb, Theme};
#[cfg(feature = "compiler")]
pub use typst::foundations::Datetime;
#[cfg(feature = "compiler")]
pub use watch::{DEFAULT_MAX_WATCHED_FILES, SourceSnapshot, SourceStamp, WatchError};

/// Public backend type for capturing ratatui frames into Typst documents.
pub type TypstBackend = backend::Capture;
/// Public error type returned by Typst export operations.
pub type TypstExportError = export::Error;
/// Public export settings for converting ratatui buffers into Typst.
pub type TypstExportOptions = export::Options;

/// Convert a ratatui buffer into a standalone Typst document.
pub fn export_buffer_to_typst(
    buffer: &ratatui::buffer::Buffer,
    options: &TypstExportOptions,
) -> Result<String, TypstExportError> {
    export::buffer_to_typst(buffer, options)
}
