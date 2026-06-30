use ratatui::backend::Backend;
use ratatui::widgets::Widget;

use super::*;

const SMALL_WIDTH: u16 = 6;
const SMALL_HEIGHT: u16 = 3;
const ZERO_SIZE: u16 = 0;
const APPENDED_LINES: u16 = 2;
const FIRST_COLUMN: u16 = 0;
const FIRST_ROW: u16 = 0;

#[test]
fn capture_draws_widget_render() {
    let mut backend = Capture::new(SMALL_WIDTH, SMALL_HEIGHT);
    let mut buffer = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(
        FIRST_COLUMN,
        FIRST_ROW,
        SMALL_WIDTH,
        SMALL_HEIGHT,
    ));
    ratatui::widgets::Paragraph::new("Hi")
        .style(ratatui::style::Style::default().fg(ratatui::style::Color::Cyan))
        .render(buffer.area, &mut buffer);

    let updates = buffer.content.iter().enumerate().map(|(index, cell)| {
        let width_cells = usize::from(SMALL_WIDTH);
        let x_index = match index.checked_rem(width_cells) {
            Some(value) => value,
            None => usize::from(FIRST_COLUMN),
        };
        let y_index = match index.checked_div(width_cells) {
            Some(value) => value,
            None => usize::from(FIRST_ROW),
        };
        let x = match u16::try_from(x_index) {
            Ok(value) => value,
            Err(_) => FIRST_COLUMN,
        };
        let y = match u16::try_from(y_index) {
            Ok(value) => value,
            Err(_) => FIRST_ROW,
        };
        (x, y, cell)
    });
    let draw_result = backend.draw(updates);

    assert!(draw_result.is_ok());
    assert_eq!(
        backend
            .buffer()
            .cell(ratatui::layout::Position::new(FIRST_COLUMN, FIRST_ROW))
            .unwrap()
            .symbol(),
        "H"
    );
    let document = backend.to_typst_document();
    assert!(document.is_ok());
    let document = document.unwrap_or_default();
    assert!(document.contains("#raw(\"H\")"));
    assert!(document.contains("#raw(\"i\")"));
}

#[test]
fn zero_sized_capture_rejects_noop_line_append_without_panic() {
    let mut backend = Capture::new(ZERO_SIZE, ZERO_SIZE);
    let append_result = backend.append_lines(APPENDED_LINES);

    assert!(append_result.is_ok());
    assert_eq!(backend.buffer().area.width, ZERO_SIZE);
    assert_eq!(backend.buffer().area.height, ZERO_SIZE);
}
