impl super::DataTable {
    /// Render the data table.
    pub fn render(
        &self,
        frame: &mut ratatui::Frame,
        area: ratatui::layout::Rect,
        block: Option<ratatui::widgets::Block>,
        style: &super::DataTableStyle,
    ) {
        #[cfg(feature = "tracing")]
        let _span = tracing::info_span!(
            "tui.widget_render",
            component = "rat-table",
            rows = self.rows.len() as u64,
            columns = self.columns.len() as u64
        )
        .entered();
        let render_area = if let Some(block) = block {
            let inner = block.inner(area);
            frame.render_widget(block, area);
            inner
        } else {
            area
        };

        if render_area.width == 0 || render_area.height == 0 {
            return;
        }

        if self.columns.is_empty() {
            return;
        }

        let visible_columns = self.get_visible_columns(render_area.width);
        if visible_columns.is_empty() {
            return;
        }

        // Compute exact column horizontal spans matching Ratatui's
        // `Table::new(..., constraints)` (Flex::Start, column_spacing = 1).
        let column_spans = compute_column_spans(&visible_columns, style.column_spacing, render_area);

        let buf = frame.buffer_mut();

        // Render header row at `render_area.y`.
        let default_style = ratatui::style::Style::default();
        let header_y = render_area.y;
        for ((col_name, width), &(col_x, col_w)) in visible_columns.iter().zip(column_spans.iter())
        {
            if col_w == 0 {
                continue;
            }
            let display_name =
                super::truncate_cell_cow(col_name, *width, &style.truncation_suffix);
            let first_line = display_name.split('\n').next().unwrap_or("");
            if style.header_style != default_style {
                buf.set_style(
                    ratatui::layout::Rect::new(col_x, header_y, col_w, 1),
                    style.header_style,
                );
            }
            write_cell_line(buf, col_x, header_y, col_w, first_line, style.header_style);
        }

        let selected_row = self.selected_row.get() as usize;
        let scroll_col = self.scroll_col.get() as usize;
        let row_window = visible_row_window(self.rows.len(), selected_row, render_area.height);

        for (offset, row_data) in self.rows[row_window.clone()].iter().enumerate() {
            let row_idx = row_window.start.saturating_add(offset);
            let y = header_y.saturating_add(1).saturating_add(offset as u16);
            let cell_style = if row_idx == selected_row {
                style.selected_style
            } else {
                style.normal_style
            };
            let needs_fill = cell_style != default_style;
            for (visible_idx, ((_, width), &(col_x, col_w))) in
                visible_columns.iter().zip(column_spans.iter()).enumerate()
            {
                if col_w == 0 {
                    continue;
                }
                let col_idx = scroll_col.saturating_add(visible_idx);
                let cell_content = row_data.get(col_idx).map_or("", String::as_str);
                let display_content =
                    super::truncate_cell_cow(cell_content, *width, &style.truncation_suffix);
                let first_line = display_content.split('\n').next().unwrap_or("");
                if needs_fill {
                    buf.set_style(
                        ratatui::layout::Rect::new(col_x, y, col_w, 1),
                        cell_style,
                    );
                }
                write_cell_line(buf, col_x, y, col_w, first_line, cell_style);
            }
        }
    }

    /// Recalculate column widths based on current min/max settings.
    pub(crate) fn recalculate_widths(&mut self) {
        self.column_widths = super::calculate_column_widths(
            &self.columns,
            &self.rows,
            super::WidthBounds::new(self.min_cell_width, self.max_cell_width),
        );
    }

    /// Get visible columns that fit within the given width.
    pub(crate) fn get_visible_columns(&self, available_width: u16) -> Vec<(&str, u16)> {
        let scroll_col = self.scroll_col.get() as usize;
        let mut visible = Vec::with_capacity(self.columns.len().saturating_sub(scroll_col));
        let mut used_width = 0_u16;

        for column_index in scroll_col..self.columns.len() {
            if let (Some(col_name), Some(&col_width)) = (
                self.columns.get(column_index),
                self.column_widths.get(column_index),
            ) {
                let spacing = if visible.is_empty() {
                    0
                } else {
                    super::DEFAULT_COLUMN_SPACING
                };
                let needed_width = col_width.saturating_add(spacing);

                if used_width.saturating_add(needed_width) <= available_width {
                    visible.push((col_name.as_str(), col_width));
                    used_width = used_width.saturating_add(needed_width);
                } else {
                    if visible.is_empty() && available_width > 0 {
                        // Not even the first column fits: show it clipped
                        // instead of drawing an empty table.
                        visible.push((col_name.as_str(), col_width.min(available_width)));
                    }
                    break;
                }
            }
        }

        visible
    }
}

/// Computes the exact slice of `rows` that Ratatui's `Table` renders in
/// `area_height` rows (accounting for the 1-row header and fresh `TableState`
/// offset 0) around `selected_row`.
fn visible_row_window(
    total_rows: usize,
    selected_row: usize,
    area_height: u16,
) -> std::ops::Range<usize> {
    let viewport_rows = usize::from(area_height.saturating_sub(1));
    if total_rows == 0 || viewport_rows == 0 {
        return 0..0;
    }
    let selected = selected_row.min(total_rows.saturating_sub(1));
    let start = selected.saturating_add(1).saturating_sub(viewport_rows);
    let end = start.saturating_add(viewport_rows).min(total_rows);
    start..end
}

/// Writes a single cell line into `buf`, taking a zero-grapheme-segmentation
/// fast path for printable ASCII while falling back to `Buffer::set_stringn`
/// for non-ASCII or control characters.
fn write_cell_line(
    buf: &mut ratatui::buffer::Buffer,
    x: u16,
    y: u16,
    max_width: u16,
    text: &str,
    style: ratatui::style::Style,
) {
    if text.bytes().all(|b| (0x20..=0x7e).contains(&b)) {
        let max_x = buf.area.right().min(x.saturating_add(max_width));
        if y < buf.area.top() || y >= buf.area.bottom() || x >= max_x {
            return;
        }
        let limit = usize::from(max_x.saturating_sub(x));
        for (offset, byte) in text.bytes().take(limit).enumerate() {
            if let Some(cell) = buf.cell_mut((x.saturating_add(offset as u16), y)) {
                cell.set_char(char::from(byte)).set_style(style);
            }
        }
    } else {
        buf.set_stringn(x, y, text, usize::from(max_width), style);
    }
}

/// Computes exact `(x, width)` column spans matching Ratatui's `Table` layout
/// (`Constraint::Length(width + column_spacing)`, `column_spacing = 1`,
/// `Flex::Start`). Uses O(columns) integer arithmetic when all columns fit and
/// delegates to Ratatui's `Layout` only when column constraints overflow
/// `render_area.width`.
fn compute_column_spans(
    visible_columns: &[(&str, u16)],
    column_spacing: u16,
    render_area: ratatui::layout::Rect,
) -> Vec<(u16, u16)> {
    const TABLE_COLUMN_GAP: u16 = 1;
    let count = visible_columns.len();
    let mut spans = Vec::with_capacity(count);
    let mut x = render_area.x;
    let right = render_area.x.saturating_add(render_area.width);
    let mut fits = true;

    for (index, &(_, width)) in visible_columns.iter().enumerate() {
        let col_w = width.saturating_add(column_spacing);
        let gap = if index + 1 < count { TABLE_COLUMN_GAP } else { 0 };
        if x.saturating_add(col_w).saturating_add(gap) > right {
            fits = false;
            break;
        }
        spans.push((x, col_w));
        x = x.saturating_add(col_w).saturating_add(gap);
    }

    if fits {
        return spans;
    }

    let constraints: Vec<ratatui::layout::Constraint> = visible_columns
        .iter()
        .map(|(_, width)| {
            ratatui::layout::Constraint::Length(width.saturating_add(column_spacing))
        })
        .collect();
    let row_area = ratatui::layout::Rect::new(render_area.x, render_area.y, render_area.width, 1);
    ratatui::layout::Layout::horizontal(constraints)
        .spacing(TABLE_COLUMN_GAP)
        .flex(ratatui::layout::Flex::Start)
        .split(row_area)
        .iter()
        .map(|rect| (rect.x, rect.width))
        .collect()
}
