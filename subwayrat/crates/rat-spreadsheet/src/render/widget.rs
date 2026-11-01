//! Ratatui widget shell for spreadsheet rendering.

/// The main spreadsheet widget
pub struct Spreadsheet<'a> {
    block: Option<ratatui::widgets::Block<'a>>,
    pub(super) style: super::theme::SpreadsheetStyle,
}

const CHROME_SURFACE_HEIGHT: u16 = 2;
const MIN_BODY_ROWS_WITH_CHROME: u16 = 1;
const FORMULA_BAR_ROW_OFFSET: u16 = 0;
const STATUS_BAR_ROW_OFFSET: u16 = 1;
const MODE_READY_LABEL: &str = "READY";
const MODE_EDITING_LABEL: &str = "EDIT";
const MODE_SELECTING_LABEL: &str = "SELECT";
const BOOL_TRUE_LABEL: &str = "yes";
const BOOL_FALSE_LABEL: &str = "no";
const EMPTY_NUMBER_LABEL: &str = "-";

impl<'a> Spreadsheet<'a> {
    /// Create a new spreadsheet widget
    pub fn new() -> Self {
        Self {
            block: None,
            style: super::theme::SpreadsheetStyle::default(),
        }
    }

    /// Set the border block
    pub fn block(mut self, block: ratatui::widgets::Block<'a>) -> Self {
        self.block = Some(block);
        self
    }

    /// Set the style
    pub fn style(mut self, style: super::theme::SpreadsheetStyle) -> Self {
        self.style = style;
        self
    }

    /// Columns and rows one page covers when this widget paints into `area`.
    ///
    /// The host reports the result into [`crate::nav::ScrollState`] before page
    /// navigation; painting computes the same extent locally and writes nothing.
    #[must_use]
    pub fn visible_extent(
        &self,
        area: ratatui::layout::Rect,
        state: &super::model::SpreadsheetState,
    ) -> (crate::ColumnCount, crate::RowCount) {
        let layout = self.layout(area, state);
        (
            crate::ColumnCount::from_host(fitting_columns(state, layout.cells_area.width)),
            crate::RowCount::from_host(usize::from(layout.cells_area.height)),
        )
    }
}

impl<'a> Default for Spreadsheet<'a> {
    fn default() -> Self {
        Self::new()
    }
}

/// Where the parts of a spreadsheet land inside one area: shared by painting and hit testing.
struct Layout {
    /// The area inside the optional block.
    inner: ratatui::layout::Rect,
    /// Column headers and row numbers share this area with the cells (below the chrome rows).
    grid_area: ratatui::layout::Rect,
    /// The cells themselves: right of the row numbers, below the column headers.
    cells_area: ratatui::layout::Rect,
    row_number_width: u16,
    chrome_height: u16,
}

impl<'a> Spreadsheet<'a> {
    fn layout(
        &self,
        area: ratatui::layout::Rect,
        state: &super::model::SpreadsheetState,
    ) -> Layout {
        let inner = self.block.as_ref().map_or(area, |block| block.inner(area));
        let row_number_width =
            super::core::calculate_row_number_width(state.grid.row_count().host());
        let chrome_height = chrome_surface_height(inner.height);
        let grid_area = ratatui::layout::Rect {
            x: inner.x,
            y: inner.y.saturating_add(chrome_height),
            width: inner.width,
            height: inner.height.saturating_sub(chrome_height),
        };
        let cells_area = ratatui::layout::Rect {
            x: grid_area.x.saturating_add(row_number_width),
            y: grid_area.y.saturating_add(super::core::HEADER_HEIGHT),
            width: grid_area.width.saturating_sub(row_number_width),
            height: grid_area.height.saturating_sub(super::core::HEADER_HEIGHT),
        };
        Layout {
            inner,
            grid_area,
            cells_area,
            row_number_width,
            chrome_height,
        }
    }

    /// The cell painted at terminal position `(x, y)` when this widget is rendered into `area`
    /// with `state`, or `None` over the block, the chrome rows, the headers, the row numbers and
    /// the blank space past the last cell. Uses the paint's own layout: the block's inner area,
    /// the chrome rows, the header row and each column's own width from the scroll offset.
    #[must_use]
    pub fn cell_at(
        &self,
        area: ratatui::layout::Rect,
        state: &super::model::SpreadsheetState,
        x: u16,
        y: u16,
    ) -> Option<crate::CellAddr> {
        let cells = self.layout(area, state).cells_area;
        if x < cells.x || x >= cells.right() || y < cells.y || y >= cells.bottom() {
            return None;
        }
        let row = state
            .scroll
            .offset_row
            .host()
            .saturating_add(usize::from(y - cells.y));
        let mut left = cells.x;
        for col in state.scroll.offset_col.host()..state.grid.col_count().host() {
            let right = left.saturating_add(state.col_width_at(crate::ColumnIndex::from_host(col)));
            if x < right {
                return (row < state.grid.row_count().host())
                    .then(|| crate::CellAddr::from_host(col, row));
            }
            left = right;
        }
        None
    }
}

impl<'a> Spreadsheet<'a> {
    /// Paints from shared references. The compatibility `StatefulWidget` impl
    /// delegates here; rendering writes nothing.
    pub fn render_ref(
        &self,
        area: ratatui::layout::Rect,
        buf: &mut ratatui::buffer::Buffer,
        state: &super::model::SpreadsheetState,
    ) {
        let layout = self.layout(area, state);
        if let Some(block) = &self.block {
            ratatui::widgets::Widget::render(block, area, buf);
        }
        let Layout {
            inner: area,
            grid_area,
            cells_area,
            row_number_width,
            chrome_height,
        } = layout;

        if area.width == 0 || area.height == 0 {
            return;
        }

        // The host reports the page extent through `visible_extent` before page
        // navigation; painting computes it locally and writes nothing.

        let projection = super::chrome::project(
            state,
            super::chrome::ProjectionRequest::new(
                area.width,
                cells_area.height,
                Some(super::chrome::HeaderGeometry {
                    row_number_width_cells: row_number_width,
                    header_height_cells: super::core::HEADER_HEIGHT,
                }),
            ),
        );
        if chrome_height != 0 {
            self.render_chrome_surfaces(area, buf, &projection);
        }

        self.render_column_headers(grid_area, buf, state, row_number_width);
        self.render_row_numbers(grid_area, buf, state, super::core::HEADER_HEIGHT);
        self.render_cells(cells_area, buf, state);
    }
}

impl<'a> ratatui::widgets::StatefulWidget for Spreadsheet<'a> {
    type State = super::model::SpreadsheetState;

    fn render(
        self,
        area: ratatui::layout::Rect,
        buf: &mut ratatui::buffer::Buffer,
        state: &mut Self::State,
    ) {
        self.render_ref(area, buf, state);
    }
}

impl<'a> Spreadsheet<'a> {
    fn render_chrome_surfaces(
        &self,
        area: ratatui::layout::Rect,
        buf: &mut ratatui::buffer::Buffer,
        projection: &super::chrome::Projection,
    ) {
        self.paint_chrome_line(
            area,
            FORMULA_BAR_ROW_OFFSET,
            &formula_bar_text(projection),
            buf,
        );
        self.paint_chrome_line(
            area,
            STATUS_BAR_ROW_OFFSET,
            &status_bar_text(projection),
            buf,
        );
    }

    fn paint_chrome_line(
        &self,
        area: ratatui::layout::Rect,
        row_offset: u16,
        text: &str,
        buf: &mut ratatui::buffer::Buffer,
    ) {
        let y = area.y.saturating_add(row_offset);
        let max_y = area.y.saturating_add(area.height);
        if y >= max_y {
            return;
        }
        let truncated = super::core::truncate_text(text, area.width);
        let mut chars = truncated.chars();
        let max_x = area.x.saturating_add(area.width);
        for x in area.x..max_x {
            let ch = chars.next().unwrap_or(super::core::SPACE);
            buf[(x, y)].set_char(ch).set_style(self.style.header_style);
        }
    }
}

fn chrome_surface_height(area_height: u16) -> u16 {
    let minimum_height = CHROME_SURFACE_HEIGHT
        .saturating_add(super::core::HEADER_HEIGHT)
        .saturating_add(MIN_BODY_ROWS_WITH_CHROME);
    if area_height >= minimum_height {
        CHROME_SURFACE_HEIGHT
    } else {
        u16::default()
    }
}

fn formula_bar_text(projection: &super::chrome::Projection) -> String {
    let target = projection
        .selected_range_label
        .as_deref()
        .unwrap_or(projection.active_target_label.as_str());
    let validator = bool_label(projection.active_column_has_validator);
    format!(
        "{target} {} validator {validator} {}",
        mode_label(projection.mode),
        projection.raw_input_text
    )
}

fn status_bar_text(projection: &super::chrome::Projection) -> String {
    let summary = &projection.status_summary;
    let diagnostics = diagnostic_suffix(&projection.diagnostics);
    format!(
        "cells {} filled {} nums {} sum {} avg {} min {} max {} err {} nf {}{diagnostics}",
        summary.total_cells,
        summary.non_empty_cells,
        summary.numeric_cells,
        summary.sum,
        optional_number_label(summary.average),
        optional_number_label(summary.minimum),
        optional_number_label(summary.maximum),
        bool_label(summary.has_errors),
        bool_label(summary.has_non_finite_numbers)
    )
}

fn diagnostic_suffix(diagnostics: &[super::chrome::Diagnostic]) -> String {
    if diagnostics.is_empty() {
        return String::new();
    }
    let labels = diagnostics
        .iter()
        .map(|diagnostic| diagnostic_code_label(diagnostic.code))
        .collect::<Vec<_>>()
        .join(",");
    format!(" diag {labels}")
}

fn diagnostic_code_label(code: super::chrome::DiagnosticCode) -> &'static str {
    match code {
        super::chrome::DiagnosticCode::ActiveTargetOutOfBounds => "active-out-of-bounds",
        super::chrome::DiagnosticCode::SelectionOutOfBounds => "selection-out-of-bounds",
        super::chrome::DiagnosticCode::TinyChromeArea => "tiny-area",
        super::chrome::DiagnosticCode::MissingHeaderGeometry => "missing-header-geometry",
        super::chrome::DiagnosticCode::InvalidHeaderGeometry => "invalid-header-geometry",
        super::chrome::DiagnosticCode::NonFiniteNumber => "non-finite-number",
        super::chrome::DiagnosticCode::ErrorValue => "error-value",
        super::chrome::DiagnosticCode::RangeSizeOverflow => "range-size-overflow",
        super::chrome::DiagnosticCode::HeaderTargetOutOfBounds => "header-target-out-of-bounds",
        super::chrome::DiagnosticCode::HeaderResizeTooNarrow => "header-resize-too-narrow",
        super::chrome::DiagnosticCode::UnsupportedHeaderCommand => "unsupported-header-command",
    }
}

fn mode_label(mode: super::chrome::Mode) -> &'static str {
    match mode {
        super::chrome::Mode::Ready => MODE_READY_LABEL,
        super::chrome::Mode::Editing => MODE_EDITING_LABEL,
        super::chrome::Mode::Selecting => MODE_SELECTING_LABEL,
    }
}

fn optional_number_label(value: Option<f64>) -> String {
    match value {
        Some(number) => number.to_string(),
        None => EMPTY_NUMBER_LABEL.to_string(),
    }
}

fn bool_label(value: bool) -> &'static str {
    if value {
        BOOL_TRUE_LABEL
    } else {
        BOOL_FALSE_LABEL
    }
}

/// Columns, from the scroll offset, that fit completely in `width_cells`.
///
/// `ScrollState::visible_cols` counts columns, not terminal cells. There is
/// always at least one so the cursor column can be scrolled into view.
fn fitting_columns(state: &super::model::SpreadsheetState, width_cells: u16) -> usize {
    let mut remaining = width_cells;
    let mut fitting = 0usize;
    for col in state.scroll.offset_col.host()..state.grid.col_count().host() {
        let width = state.col_width_at(crate::ColumnIndex::from_host(col));
        if width > remaining {
            break;
        }
        remaining = remaining.saturating_sub(width);
        fitting = fitting.saturating_add(1);
    }
    fitting.max(1)
}

#[cfg(test)]
mod render_purity {
    use super::*;

    #[test]
    fn rendering_does_not_mutate_spreadsheet_state() {
        let mut state = super::super::model::SpreadsheetState::from_zero_based_u64(9, 40)
            .expect("test dimensions");
        for row in 0..6u64 {
            for col in 0..4u64 {
                crate::cell::Grid::set(
                    &mut state.grid,
                    crate::cell::CellAddr::from_host(col as usize, row as usize),
                    crate::cell::CellValue::Text(format!("c{col}r{row}")),
                );
            }
        }
        state
            .scroll
            .ensure_visible(crate::cell::CellAddr::from_host(3, 5));
        let before = (
            state.cursor.position,
            state.cursor.anchor,
            state.scroll.offset_row,
            state.scroll.offset_col,
            state.scroll.visible_rows,
            state.scroll.visible_cols,
            state.edit.editing,
            state.edit.buffer.clone(),
            state.grid.row_count(),
            state.grid.col_count(),
        );

        for (width, height) in [(40u16, 6u16), (40, 20)] {
            let area = ratatui::layout::Rect::new(0, 0, width, height);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            ratatui::widgets::StatefulWidget::render(
                Spreadsheet::new(),
                area,
                &mut buffer,
                &mut state,
            );
        }

        assert_eq!(
            (
                state.cursor.position,
                state.cursor.anchor,
                state.scroll.offset_row,
                state.scroll.offset_col,
                state.scroll.visible_rows,
                state.scroll.visible_cols,
                state.edit.editing,
                state.edit.buffer.clone(),
                state.grid.row_count(),
                state.grid.col_count(),
            ),
            before,
            "rendering wrote spreadsheet state"
        );
    }
}
