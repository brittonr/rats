use ratatui::backend::Backend;

const NEXT_CELL_OFFSET: usize = 1;
const NEXT_COLUMN_OFFSET: u16 = 1;
const LAST_INDEX_OFFSET: u16 = 1;

/// Ratatui backend that captures frames for Typst export.
///
/// This is the vendored `ratatypst-core::TypstBackend` role, adapted for
/// subwayrat: it performs no terminal I/O and exposes standalone document
/// export methods.
#[derive(Debug, Clone)]
pub struct Capture {
    buffer: ratatui::buffer::Buffer,
    scrollback: ratatui::buffer::Buffer,
    pos: ratatui::layout::Position,
}

impl Capture {
    /// Create a capture backend with a fixed terminal-cell size.
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            buffer: ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, width, height)),
            scrollback: ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, width, 0)),
            pos: ratatui::layout::Position::ORIGIN,
        }
    }

    /// Return the current captured frame buffer.
    pub const fn buffer(&self) -> &ratatui::buffer::Buffer {
        &self.buffer
    }

    /// Return captured scrollback produced via [`Backend::append_lines`].
    pub const fn scrollback(&self) -> &ratatui::buffer::Buffer {
        &self.scrollback
    }

    /// Serialize the captured frame with default export options.
    pub fn to_typst_document(&self) -> Result<String, crate::TypstExportError> {
        self.to_typst_document_with(&crate::TypstExportOptions::default())
    }

    /// Serialize the captured frame with caller-provided options.
    pub fn to_typst_document_with(
        &self,
        options: &crate::TypstExportOptions,
    ) -> Result<String, crate::TypstExportError> {
        crate::export::buffer_to_typst(&self.buffer, options)
    }

    /// Compatibility helper matching the original ratatypst API shape.
    pub fn to_vec(&self) -> Vec<u8> {
        self.to_string().into_bytes()
    }
}

impl core::fmt::Display for Capture {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let document = self.to_typst_document().map_err(|_| core::fmt::Error)?;
        f.write_str(&document)
    }
}

impl Backend for Capture {
    type Error = core::convert::Infallible;

    fn draw<'a, I>(&mut self, content: I) -> Result<(), Self::Error>
    where
        I: Iterator<Item = (u16, u16, &'a ratatui::buffer::Cell)>,
    {
        for (x, y, cell) in content {
            self.buffer[(x, y)] = cell.clone();
        }
        Ok(())
    }

    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn get_cursor_position(&mut self) -> Result<ratatui::layout::Position, Self::Error> {
        Ok(self.pos)
    }

    fn set_cursor_position<P: Into<ratatui::layout::Position>>(
        &mut self,
        position: P,
    ) -> Result<(), Self::Error> {
        self.pos = position.into();
        Ok(())
    }

    fn clear(&mut self) -> Result<(), Self::Error> {
        self.buffer.reset();
        Ok(())
    }

    fn clear_region(&mut self, clear_type: ratatui::backend::ClearType) -> Result<(), Self::Error> {
        let width = self.buffer.area.width;
        let height = self.buffer.area.height;
        if width == 0 || height == 0 {
            return Ok(());
        }

        let last_column = width.saturating_sub(LAST_INDEX_OFFSET);
        match clear_type {
            ratatui::backend::ClearType::All => self.clear(),
            ratatui::backend::ClearType::AfterCursor => {
                let index_after_cursor = self
                    .buffer
                    .index_of(self.pos.x, self.pos.y)
                    .saturating_add(NEXT_CELL_OFFSET);
                reset_region(&mut self.buffer.content[index_after_cursor..]);
                Ok(())
            }
            ratatui::backend::ClearType::BeforeCursor => {
                let cursor_index = self.buffer.index_of(self.pos.x, self.pos.y);
                reset_region(&mut self.buffer.content[..cursor_index]);
                Ok(())
            }
            ratatui::backend::ClearType::CurrentLine => {
                let line_start_index = self.buffer.index_of(0, self.pos.y);
                let line_end_index = self.buffer.index_of(last_column, self.pos.y);
                reset_region(&mut self.buffer.content[line_start_index..=line_end_index]);
                Ok(())
            }
            ratatui::backend::ClearType::UntilNewLine => {
                let cursor_index = self.buffer.index_of(self.pos.x, self.pos.y);
                let line_end_index = self.buffer.index_of(last_column, self.pos.y);
                reset_region(&mut self.buffer.content[cursor_index..=line_end_index]);
                Ok(())
            }
        }
    }

    fn append_lines(&mut self, line_count: u16) -> Result<(), Self::Error> {
        let ratatui::layout::Position { x: cur_x, y: cur_y } = self.get_cursor_position()?;
        let ratatui::layout::Rect { width, height, .. } = self.buffer.area;

        if line_count == 0 || width == 0 || height == 0 {
            return Ok(());
        }

        let new_cursor_x = cur_x
            .saturating_add(NEXT_COLUMN_OFFSET)
            .min(width.saturating_sub(LAST_INDEX_OFFSET));
        let max_y = height.saturating_sub(LAST_INDEX_OFFSET);
        let lines_after_cursor = max_y.saturating_sub(cur_y);

        if line_count > lines_after_cursor {
            let scroll_by = usize::from(line_count.saturating_sub(lines_after_cursor));
            let width_cells = usize::from(width);
            let scroll_cells = width_cells.saturating_mul(scroll_by);
            let cells_to_scrollback = self.buffer.content.len().min(scroll_cells);

            append_to_scrollback(
                &mut self.scrollback,
                self.buffer.content.splice(
                    0..cells_to_scrollback,
                    core::iter::repeat_with(Default::default).take(cells_to_scrollback),
                ),
            );
            self.buffer.content.rotate_left(cells_to_scrollback);
            let blank_scrollback_cells = scroll_cells.saturating_sub(cells_to_scrollback);
            append_to_scrollback(
                &mut self.scrollback,
                core::iter::repeat_with(Default::default).take(blank_scrollback_cells),
            );
        }

        let new_cursor_y = cur_y.saturating_add(line_count).min(max_y);
        self.set_cursor_position(ratatui::layout::Position::new(new_cursor_x, new_cursor_y))?;
        Ok(())
    }

    fn size(&self) -> Result<ratatui::layout::Size, Self::Error> {
        Ok(self.buffer.area.as_size())
    }

    fn window_size(&mut self) -> Result<ratatui::backend::WindowSize, Self::Error> {
        Ok(ratatui::backend::WindowSize {
            columns_rows: self.buffer.area.as_size(),
            pixels: ratatui::layout::Size::ZERO,
        })
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

fn reset_region(region: &mut [ratatui::buffer::Cell]) {
    for cell in region {
        cell.reset();
    }
}

fn append_to_scrollback(
    scrollback: &mut ratatui::buffer::Buffer,
    cells: impl IntoIterator<Item = ratatui::buffer::Cell>,
) {
    let width = usize::from(scrollback.area.width);
    if width == 0 {
        return;
    }
    assert!(width > 0);

    scrollback.content.extend(cells);
    let max_scrollback_rows = usize::from(u16::MAX);
    let new_height = match scrollback.content.len().checked_div(width) {
        Some(row_count) => row_count.min(max_scrollback_rows),
        None => return,
    };
    assert!(new_height <= max_scrollback_rows);
    let max_scrollback_cells = width.saturating_mul(max_scrollback_rows);
    let keep_from = scrollback
        .content
        .len()
        .saturating_sub(max_scrollback_cells);
    scrollback.content.drain(0..keep_from);
    scrollback.area.height = match u16::try_from(new_height) {
        Ok(height) => height,
        Err(_) => u16::MAX,
    };
}

#[cfg(test)]
mod tests {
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
            let x_index = index % width_cells;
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
}
