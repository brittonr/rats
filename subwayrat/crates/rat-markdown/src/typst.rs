//! Typst fenced snippets for markdown.
//!
//! Enabled only by the `typst` feature. A successful fence produces one
//! auto-sized page and a [`PreparedPage`]; the application shell writes the
//! prepared bytes at the fence's line anchor. Compile or preparation failure
//! falls back to the existing source-text fence and retains typed diagnostics.

use rat_typst::{
    CompileAppearance, CompileOutput, Compiler, CompilerOptions, Diagnostic,
    DiagnosticSeverity, ImageOptions, PageMode, PreparedPage, RasterOptions, Theme,
};
use ratatui::text::{Line, Span};

use super::{
    FenceSink, MarkdownStyle, SyntaxHighlighter, render_markdown_with_sink,
};

/// Options for the typst fence renderer.
#[derive(Debug, Clone, Default)]
pub struct TypstFenceOptions {
    /// Compiler root and fixed-date policy.
    pub compiler: CompilerOptions,
    /// Theme tokens injected before fence source.
    pub theme: Theme,
    /// Replace chromatic tokens with the monochrome recipe.
    pub no_color: bool,
    /// Per-fence raster limits.
    pub raster: RasterOptions,
    /// Terminal protocol and bounds for the prepared image.
    pub image: ImageOptions,
}

/// One fenced typst block.
#[derive(Debug, Clone)]
pub struct TypstFence {
    /// Line index in [`TypstMarkdown::lines`] where the image or fallback
    /// starts.
    pub start_line: usize,
    /// Fence source without the opening and closing markers.
    pub source: String,
    /// Prepared page when compilation and rasterization succeeded.
    pub image: Option<PreparedPage>,
    /// Typst errors and warnings for this fence.
    pub diagnostics: Vec<Diagnostic>,
}

/// Markdown lines plus typst fence records.
#[derive(Debug, Clone, Default)]
pub struct TypstMarkdown {
    /// Rendered markdown lines. Successful fences contribute one marker line.
    pub lines: Vec<Line<'static>>,
    /// One record per typst fence, successful or not.
    pub fences: Vec<TypstFence>,
}

/// Reusable typst fence renderer.
///
/// The compiler, font book, and world are retained across fences and across
/// calls, so repeated previews do not reload embedded fonts.
pub struct TypstFenceRenderer {
    compiler: Compiler,
    theme: Theme,
    no_color: bool,
    raster: RasterOptions,
    image: ImageOptions,
}

impl TypstFenceRenderer {
    /// Creates a renderer from explicit options.
    #[must_use]
    pub fn new(options: TypstFenceOptions) -> Self {
        Self {
            compiler: Compiler::new(options.compiler),
            theme: options.theme,
            no_color: options.no_color,
            raster: options.raster,
            image: options.image,
        }
    }

    /// Replaces theme tokens.
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    /// Sets the no-colour policy.
    pub fn set_no_color(&mut self, no_color: bool) {
        self.no_color = no_color;
    }

    /// Replaces raster settings.
    pub fn set_raster_options(&mut self, raster: RasterOptions) {
        self.raster = raster;
    }

    /// Replaces terminal image options.
    pub fn set_image_options(&mut self, image: ImageOptions) {
        self.image = image;
    }

    /// Renders markdown, compiling typst fences with the retained compiler.
    pub fn render_markdown(
        &mut self,
        text: &str,
        style: &MarkdownStyle,
        highlighter: &dyn SyntaxHighlighter,
    ) -> TypstMarkdown {
        let mut fences = Vec::new();
        let lines = {
            let mut sink = TypstFenceSink {
                renderer: self,
                fences: &mut fences,
            };
            render_markdown_with_sink(text, style, highlighter, &mut sink)
        };
        TypstMarkdown { lines, fences }
    }

    fn render_block(&mut self, source: &str) -> RenderedFence {
        let appearance = CompileAppearance {
            theme: self.theme,
            no_color: self.no_color,
            page_mode: PageMode::Auto,
        };
        let CompileOutput {
            document,
            mut diagnostics,
        } = self.compiler.compile_with_appearance(source, appearance);
        if let Some(document) = document {
            if document.page_count() == 0 {
                diagnostics.push(render_error("typst fence produced no pages"));
                return RenderedFence {
                    image: None,
                    diagnostics,
                };
            }
            let rendered = document.render_page(0, &self.raster).and_then(|page| {
                PreparedPage::prepare(page, &self.image)
            });
            match rendered {
                Ok(image) => {
                    return RenderedFence {
                        image: Some(image),
                        diagnostics,
                    };
                }
                Err(error) => diagnostics.push(render_error(&error.to_string())),
            }
        }
        RenderedFence {
            image: None,
            diagnostics,
        }
    }
}

struct RenderedFence {
    image: Option<PreparedPage>,
    diagnostics: Vec<Diagnostic>,
}

fn render_error(message: &str) -> Diagnostic {
    Diagnostic {
        severity: DiagnosticSeverity::Error,
        message: message.to_string(),
        hints: Vec::new(),
        location: None,
    }
}

struct TypstFenceSink<'a> {
    renderer: &'a mut TypstFenceRenderer,
    fences: &'a mut Vec<TypstFence>,
}

impl FenceSink for TypstFenceSink<'_> {
    fn intercept(&mut self, language: &str) -> bool {
        language.eq_ignore_ascii_case("typst")
    }

    fn render(
        &mut self,
        start_line: usize,
        _language: &str,
        source: &str,
        style: &MarkdownStyle,
    ) -> Option<Vec<Line<'static>>> {
        let rendered = self.renderer.render_block(source);
        let marker = rendered.image.as_ref().map(|image| {
            Line::from(Span::styled(
                format!(
                    "[typst image: {}x{} px]",
                    image.rendered().width(),
                    image.rendered().height()
                ),
                style.code_fence,
            ))
        });
        self.fences.push(TypstFence {
            start_line,
            source: source.to_string(),
            image: rendered.image,
            diagnostics: rendered.diagnostics,
        });
        marker.map(|line| vec![line])
    }
}
