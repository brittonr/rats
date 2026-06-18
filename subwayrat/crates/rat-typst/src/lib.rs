//! Typst export support for ratatui widgets.
//!
//! This crate vendors the core `ratatypst` idea into subwayrat: render normal
//! ratatui widgets into a buffer, then serialize that buffer as a standalone
//! Typst document for screenshots, docs, and visual snapshot tests.

mod backend;
mod export;

pub use backend::TypstBackend;
pub use export::{
    DEFAULT_CELL_HEIGHT_EM, DEFAULT_CELL_WIDTH_EM, DEFAULT_FONT_FAMILY, DEFAULT_FONT_SIZE_PT,
    DEFAULT_PAGE_MARGIN_PT, ExportDimension, TypstExportError, render_to_typst,
    render_to_typst_with,
};

/// Public export settings for converting ratatui buffers into Typst.
pub type TypstExportOptions = export::Options;

/// Convert a ratatui buffer into a standalone Typst document.
pub fn export_buffer_to_typst(
    buffer: &ratatui::buffer::Buffer,
    options: &TypstExportOptions,
) -> Result<String, TypstExportError> {
    export::buffer_to_typst(buffer, options)
}
