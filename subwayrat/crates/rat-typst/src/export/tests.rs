const TEST_WIDTH: u16 = 8;
const TEST_HEIGHT: u16 = 3;
const FIRST_COLUMN: u16 = 0;
const FIRST_ROW: u16 = 0;
const SECOND_COLUMN: u16 = 1;
const WIDE_BUFFER_WIDTH: u16 = 2;
const WIDE_BUFFER_HEIGHT: u16 = 1;
const INDEXED_BLUE_BACKGROUND: u8 = 17;
const INVALID_DIMENSION: super::ExportDimension = 0.0;
const NON_FINITE_DIMENSION: super::ExportDimension = super::ExportDimension::NAN;
const NEGATIVE_DIMENSION: super::ExportDimension = -1.0;

#[test]
fn exports_buffer_as_standalone_document() {
    let mut buffer = empty_test_buffer(ratatui::layout::Size::new(TEST_WIDTH, TEST_HEIGHT));
    buffer.set_string(
        FIRST_COLUMN,
        FIRST_ROW,
        "Hi",
        ratatui::style::Style::new()
            .fg(ratatui::style::Color::Cyan)
            .bg(ratatui::style::Color::Indexed(INDEXED_BLUE_BACKGROUND))
            .add_modifier(ratatui::style::Modifier::BOLD | ratatui::style::Modifier::UNDERLINED),
    );

    let document = super::buffer_to_typst(&buffer, &super::Options::new());

    assert!(document.is_ok());
    assert!(document.as_ref().is_ok_and(|doc| doc.contains("#set page")));
    assert!(
        document
            .as_ref()
            .is_ok_and(|doc| doc.contains(super::DEFAULT_FONT_FAMILY))
    );
    assert!(
        document
            .as_ref()
            .is_ok_and(|doc| doc.contains("#raw(\"H\")"))
    );
    assert!(
        document
            .as_ref()
            .is_ok_and(|doc| doc.contains("#raw(\"i\")"))
    );
    assert!(
        document
            .as_ref()
            .is_ok_and(|doc| doc.contains("rgb(\"#008080\")"))
    );
    assert!(
        document
            .as_ref()
            .is_ok_and(|doc| doc.contains("rgb(\"#00005f\")"))
    );
    assert!(
        document
            .as_ref()
            .is_ok_and(|doc| doc.contains("weight: \"bold\""))
    );
    assert!(
        document
            .as_ref()
            .is_ok_and(|doc| doc.contains("#underline"))
    );
}

#[test]
fn render_helper_exports_widget() {
    let document = super::render_to_typst(
        ratatui::layout::Size::new(TEST_WIDTH, TEST_HEIGHT),
        |frame| {
            frame.render_widget(
                ratatui::widgets::Paragraph::new("OK")
                    .block(ratatui::widgets::Block::new().borders(ratatui::widgets::Borders::ALL)),
                frame.area(),
            );
        },
    );

    assert!(document.is_ok());
    assert!(
        document
            .as_ref()
            .is_ok_and(|doc| doc.contains("#raw(\"O\")"))
    );
    assert!(
        document
            .as_ref()
            .is_ok_and(|doc| doc.contains("#raw(\"K\")"))
    );
}

#[test]
fn skips_overwritten_cells_for_wide_symbols() {
    let mut buffer = empty_test_buffer(ratatui::layout::Size::new(
        WIDE_BUFFER_WIDTH,
        WIDE_BUFFER_HEIGHT,
    ));
    buffer[(FIRST_COLUMN, FIRST_ROW)].set_symbol("界");
    buffer[(SECOND_COLUMN, FIRST_ROW)].set_symbol("x");

    let document = super::buffer_to_typst(&buffer, &super::Options::new());

    assert!(document.is_ok());
    assert!(
        document
            .as_ref()
            .is_ok_and(|doc| doc.contains("#raw(\"界\")"))
    );
    assert!(
        document
            .as_ref()
            .is_ok_and(|doc| !doc.contains("#raw(\"x\")"))
    );
}

#[test]
fn escapes_string_content() {
    let mut buffer = empty_test_buffer(ratatui::layout::Size::new(TEST_WIDTH, TEST_HEIGHT));
    buffer[(FIRST_COLUMN, FIRST_ROW)].set_symbol("\\");
    buffer[(SECOND_COLUMN, FIRST_ROW)].set_symbol("\"");

    let document = super::buffer_to_typst(&buffer, &super::Options::new());

    assert!(document.is_ok());
    assert!(
        document
            .as_ref()
            .is_ok_and(|doc| doc.contains("#raw(\"\\\\\")"))
    );
    assert!(
        document
            .as_ref()
            .is_ok_and(|doc| doc.contains("#raw(\"\\\"\")"))
    );
}

#[test]
fn rejects_empty_font_family() {
    let buffer = empty_test_buffer(ratatui::layout::Size::new(TEST_WIDTH, TEST_HEIGHT));
    let options = super::Options::new().with_font_family(" ");

    let document = super::buffer_to_typst(&buffer, &options);

    assert_eq!(document, Err(super::TypstExportError::EmptyFontFamily));
}

#[test]
fn rejects_non_positive_cell_dimensions() {
    let options =
        super::Options::new().with_cell_size_em(INVALID_DIMENSION, super::DEFAULT_CELL_HEIGHT_EM);

    let result = options.validate();

    assert_eq!(
        result,
        Err(super::TypstExportError::NonPositiveDimension {
            name: "cell_width_em",
            value: INVALID_DIMENSION,
        }),
    );
}

#[test]
fn rejects_non_finite_font_size() {
    let options = super::Options::new().with_font_size_pt(NON_FINITE_DIMENSION);

    let result = options.validate();

    assert_eq!(
        result,
        Err(super::TypstExportError::NonFiniteDimension {
            name: "font_size_pt",
        }),
    );
}

#[test]
fn rejects_negative_page_margin() {
    let options = super::Options::new().with_page_margin_pt(NEGATIVE_DIMENSION);

    let result = options.validate();

    assert_eq!(
        result,
        Err(super::TypstExportError::NegativeDimension {
            name: "page_margin_pt",
            value: NEGATIVE_DIMENSION,
        }),
    );
}

fn empty_test_buffer(size: ratatui::layout::Size) -> ratatui::buffer::Buffer {
    ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(
        FIRST_COLUMN,
        FIRST_ROW,
        size.width,
        size.height,
    ))
}
