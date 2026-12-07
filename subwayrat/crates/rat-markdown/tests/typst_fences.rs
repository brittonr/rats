#![cfg(feature = "typst")]

use std::sync::{Mutex, MutexGuard};

use rat_markdown::{MarkdownStyle, PlainHighlighter, TypstFenceOptions, TypstFenceRenderer};
use rat_typst::{CompilerOptions, Datetime};
use ratatui::style::Style;

static TEST_LOCK: Mutex<()> = Mutex::new(());
const FIXED_YEAR: i32 = 2024;
const FIXED_MONTH: u8 = 1;
const FIXED_DAY: u8 = 1;
const FIXTURE_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/root");

fn test_lock() -> MutexGuard<'static, ()> {
    TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn renderer(root: Option<&str>) -> TypstFenceRenderer {
    let mut compiler = CompilerOptions::new()
        .with_today(Datetime::from_ymd(FIXED_YEAR, FIXED_MONTH, FIXED_DAY).expect("fixed date"));
    if let Some(root) = root {
        compiler = compiler.with_root(root);
    }
    TypstFenceRenderer::new(TypstFenceOptions {
        compiler,
        ..TypstFenceOptions::default()
    })
}

fn line_text(line: &ratatui::text::Line<'_>) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

#[test]
fn typst_fence_compiles_to_an_auto_sized_image() {
    let _guard = test_lock();
    let mut renderer = renderer(None);
    let markdown = "before\n\n```typst\n$sum_(i=1)^n i$\n```\n\nafter";
    let rendered = renderer.render_markdown(
        markdown,
        &MarkdownStyle::from_base(Style::default()),
        &PlainHighlighter,
    );

    assert_eq!(rendered.fences.len(), 1);
    let fence = &rendered.fences[0];
    assert!(
        fence.image.is_some(),
        "diagnostics: {:?}",
        fence.diagnostics
    );
    assert!(fence.diagnostics.is_empty());
    let image = fence.image.as_ref().expect("prepared fence image");
    assert!(image.rendered().width() > 0 && image.rendered().height() > 0);
    assert!(
        line_text(&rendered.lines[fence.start_line]).contains("[typst image:"),
        "marker line: {:?}",
        line_text(&rendered.lines[fence.start_line])
    );
    assert_eq!(line_text(&rendered.lines[0]), "before");
}

#[test]
fn failed_typst_fence_falls_back_to_source_text() {
    let _guard = test_lock();
    let mut renderer = renderer(None);
    let markdown = "```typst\n#panic(\"fence failure\")\n```";
    let rendered = renderer.render_markdown(
        markdown,
        &MarkdownStyle::from_base(Style::default()),
        &PlainHighlighter,
    );

    let fence = &rendered.fences[0];
    assert!(fence.image.is_none());
    assert!(
        fence
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("fence failure"))
    );
    let text = rendered
        .lines
        .iter()
        .map(line_text)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("─── typst"));
    assert!(text.contains("#panic(\"fence failure\")"));
}

#[test]
fn fence_file_access_stays_inside_the_caller_root() {
    let _guard = test_lock();
    let mut renderer = renderer(Some(FIXTURE_ROOT));

    let allowed = renderer.render_markdown(
        "```typst\n#read(\"allowed.txt\")\n```",
        &MarkdownStyle::from_base(Style::default()),
        &PlainHighlighter,
    );
    assert!(allowed.fences[0].image.is_some());

    let escaped = renderer.render_markdown(
        "```typst\n#read(\"../outside.txt\")\n```",
        &MarkdownStyle::from_base(Style::default()),
        &PlainHighlighter,
    );
    assert!(escaped.fences[0].image.is_none());
    assert!(!escaped.fences[0].diagnostics.is_empty());
}

#[test]
fn no_color_fence_still_compiles() {
    let _guard = test_lock();
    let mut renderer = renderer(None);
    renderer.set_theme(rat_typst::Theme {
        text: Some(rat_typst::Rgb::new(255, 0, 0)),
        page: Some(rat_typst::Rgb::new(0, 0, 255)),
    });
    renderer.set_no_color(true);
    let rendered = renderer.render_markdown(
        "```typst\nMonochrome fence\n```",
        &MarkdownStyle::from_base(Style::default()),
        &PlainHighlighter,
    );

    assert!(rendered.fences[0].image.is_some());
    assert!(rendered.fences[0].diagnostics.is_empty());
}

#[test]
fn no_color_fence_raster_differs_from_themed_fence() {
    let _guard = test_lock();
    let mut renderer = renderer(None);
    renderer.set_theme(rat_typst::Theme {
        text: Some(rat_typst::Rgb::new(255, 0, 0)),
        page: Some(rat_typst::Rgb::new(0, 0, 255)),
    });
    let markdown = "```typst\nThemed fence\n```";
    let styled = renderer.render_markdown(
        markdown,
        &MarkdownStyle::from_base(Style::default()),
        &PlainHighlighter,
    );
    let themed_hash = styled.fences[0]
        .image
        .as_ref()
        .expect("themed fence image")
        .rendered()
        .content_hash();

    renderer.set_no_color(true);
    let monochrome = renderer.render_markdown(
        markdown,
        &MarkdownStyle::from_base(Style::default()),
        &PlainHighlighter,
    );
    let monochrome_hash = monochrome.fences[0]
        .image
        .as_ref()
        .expect("monochrome fence image")
        .rendered()
        .content_hash();

    assert_ne!(themed_hash, monochrome_hash);
}
