const TEST_WIDTH: u16 = 8;
const TEST_HEIGHT: u16 = 3;
const FIRST_COLUMN: u16 = 0;
const FIRST_ROW: u16 = 0;
const SECOND_COLUMN: u16 = 1;
const WIDE_BUFFER_WIDTH: u16 = 2;
const WIDE_BUFFER_HEIGHT: u16 = 1;
const WIDE_THEN_NARROW_WIDTH: u16 = 3;
const WIDE_THEN_NARROW_COLUMN: u16 = 2;
const INDEXED_BLUE_BACKGROUND: u8 = 17;
const INVALID_DIMENSION: f32 = 0.0;
const NON_FINITE_DIMENSION: f32 = f32::NAN;
const NEGATIVE_DIMENSION: f32 = -1.0;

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
fn wide_symbols_take_the_width_of_the_cells_they_cover() {
    let mut buffer = empty_test_buffer(ratatui::layout::Size::new(
        WIDE_THEN_NARROW_WIDTH,
        WIDE_BUFFER_HEIGHT,
    ));
    buffer[(FIRST_COLUMN, FIRST_ROW)].set_symbol("界");
    buffer[(WIDE_THEN_NARROW_COLUMN, FIRST_ROW)].set_symbol("x");

    let document = super::buffer_to_typst(&buffer, &super::Options::new()).expect("export");

    // "界" covers two cells, so its box is two cell widths wide and "x" still
    // starts in column 2.
    assert!(
        document.contains("#box(width: rat-cell-width * 2, height: rat-cell-height)"),
        "{document}"
    );
}

#[test]
fn reversed_text_without_a_background_stays_readable() {
    let mut buffer = empty_test_buffer(ratatui::layout::Size::new(TEST_WIDTH, TEST_HEIGHT));
    buffer.set_string(
        FIRST_COLUMN,
        FIRST_ROW,
        "A",
        ratatui::style::Style::new().add_modifier(ratatui::style::Modifier::REVERSED),
    );

    let document = super::buffer_to_typst(&buffer, &super::Options::new()).expect("export");

    // The swapped fill is the default foreground (#dcdcdc); the glyph must
    // not be drawn in that same colour.
    assert!(
        document.contains("fill: rgb(\"#dcdcdc\"))[#text(fill: rgb(\"#000000\"))[#raw(\"A\")]]"),
        "{document}"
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

    assert_eq!(document, Err(super::Error::EmptyFontFamily));
}

#[test]
fn rejects_non_positive_cell_dimensions_before_options_exist() {
    let result = super::Options::new().try_with_cell_size_em(INVALID_DIMENSION, 1.15);

    assert_eq!(
        result,
        Err(super::Error::NonPositiveDimension {
            name: "cell_width_em",
            value: INVALID_DIMENSION,
        }),
    );
}

#[test]
fn rejects_non_finite_font_size_before_options_exist() {
    let result = super::Options::new().try_with_font_size_pt(NON_FINITE_DIMENSION);

    assert_eq!(
        result,
        Err(super::Error::NonFiniteDimension {
            name: "font_size_pt",
        }),
    );
}

#[test]
fn rejects_negative_page_margin_before_options_exist() {
    let result = super::Options::new().try_with_page_margin_pt(NEGATIVE_DIMENSION);

    assert_eq!(
        result,
        Err(super::Error::NegativeDimension {
            name: "page_margin_pt",
            value: NEGATIVE_DIMENSION,
        }),
    );
}

#[test]
fn typed_custom_units_preserve_typst_formatting() {
    let options = super::Options::new()
        .with_font_size(super::PositiveTypstPoints::try_new(12.0).unwrap())
        .with_cell_size(
            super::TypstEm::try_new(0.5).unwrap(),
            super::TypstEm::try_new(1.25).unwrap(),
        )
        .with_page_margin(super::TypstPoints::try_new(2.0).unwrap());
    let buffer = empty_test_buffer(ratatui::layout::Size::new(TEST_WIDTH, TEST_HEIGHT));
    let output = super::buffer_to_typst(&buffer, &options).unwrap();

    assert!(output.contains("margin: 2pt"));
    assert!(output.contains("size: 12pt"));
    assert!(output.contains("rat-cell-width = 0.5em"));
    assert!(output.contains("rat-cell-height = 1.25em"));
}

fn empty_test_buffer(size: ratatui::layout::Size) -> ratatui::buffer::Buffer {
    ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(
        FIRST_COLUMN,
        FIRST_ROW,
        size.width,
        size.height,
    ))
}

#[test]
fn raw_spans_follow_the_configured_font_and_size() {
    // Typst's `raw` sets its own font (DejaVu Sans Mono) and 0.8em size unless a show rule
    // overrides it, which would ignore both export options for every glyph.
    let mut buffer = empty_test_buffer(ratatui::layout::Size::new(TEST_WIDTH, TEST_HEIGHT));
    buffer.set_string(FIRST_COLUMN, FIRST_ROW, "x", ratatui::style::Style::new());

    let document = super::buffer_to_typst(&buffer, &super::Options::new()).expect("document");

    let show_rule = "#show raw: set text(font:";
    let rule_at = document.find(show_rule).expect("a raw show rule");
    let first_raw = document.find("#raw(").expect("a raw span");
    assert!(rule_at < first_raw, "the show rule must precede the spans");
}
