//! Typst export support for ratatui widgets.
//!
//! This crate vendors the core `ratatypst` idea into subwayrat: render normal
//! ratatui widgets into a buffer, then serialize that buffer as a standalone
//! Typst document for screenshots, docs, and visual snapshot tests.

mod backend;
mod export;

pub use export::{
    DEFAULT_CELL_HEIGHT_EM, DEFAULT_CELL_WIDTH_EM, DEFAULT_FONT_FAMILY, DEFAULT_FONT_SIZE_PT,
    DEFAULT_PAGE_MARGIN_PT, render_to_typst, render_to_typst_with,
};

/// Public backend type for capturing ratatui frames into Typst documents.
pub type TypstBackend = backend::Capture;
/// Public measurement type used by Typst exporter options.
pub type ExportDimension = export::Dimension;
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
