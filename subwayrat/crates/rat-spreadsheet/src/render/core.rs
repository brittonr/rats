//! Pure rendering helpers for spreadsheet display values and geometry.

pub(super) const DEFAULT_COLUMN_WIDTH: u16 = 10;
pub(super) const MIN_COLUMN_WIDTH: u16 = 3;
pub(super) const MIN_ROW_NUMBER_WIDTH: u16 = 3;
pub(super) const HEADER_HEIGHT: u16 = 1;
pub(super) const ROW_NUMBER_DISPLAY_OFFSET: usize = 1;
pub(super) const ALPHABET_SIZE: usize = 26;
pub(super) const COLUMN_NAME_BUFFER_WIDTH: usize = 8;
pub(super) const MAX_FORMULA_DISPLAY_DEPTH: usize = 32;
pub(super) const VISUAL_CURSOR: char = '|';
pub(super) const SPACE: char = ' ';
const COLUMN_A: char = 'A';
const FALLBACK_FORMULA_VALUE: &str = "#CYCLE!";

pub(super) struct CellPaintParams {
    pub(super) x_cells: u16,
    pub(super) y_cells: u16,
    pub(super) width_cells: u16,
}

pub(super) struct HorizontalSpan {
    pub(super) origin_x_cells: u16,
    pub(super) cell_width: u16,
    pub(super) content_width: u16,
}

pub(super) fn col_name(col: usize) -> String {
    let mut current = col;
    let mut letters = Vec::with_capacity(COLUMN_NAME_BUFFER_WIDTH);
    for _ in 0..COLUMN_NAME_BUFFER_WIDTH {
        let remainder = current % ALPHABET_SIZE;
        letters.push(uppercase_ascii_letter(remainder));
        if current < ALPHABET_SIZE {
            break;
        }
        current = current
            .checked_div(ALPHABET_SIZE)
            .unwrap_or_default()
            .saturating_sub(ROW_NUMBER_DISPLAY_OFFSET);
    }
    letters.into_iter().rev().collect()
}

fn uppercase_ascii_letter(offset: usize) -> char {
    let base_codepoint = u32::from(COLUMN_A);
    let letter_delta = match u32::try_from(offset) {
        Ok(converted) => converted,
        Err(_) => u32::default(),
    };
    char::from_u32(base_codepoint.saturating_add(letter_delta)).unwrap_or(COLUMN_A)
}

pub(super) fn calculate_row_number_width(row_count: usize) -> u16 {
    if row_count == 0 {
        MIN_ROW_NUMBER_WIDTH
    } else {
        u16_from_usize(row_count.to_string().len()).max(MIN_ROW_NUMBER_WIDTH)
    }
}

pub(super) fn format_cell_value(value: &crate::cell::CellValue) -> (String, bool) {
    let mut current = value;
    for _ in 0..MAX_FORMULA_DISPLAY_DEPTH {
        match current {
            crate::cell::CellValue::Empty => return (String::new(), false),
            crate::cell::CellValue::Text(s) => return (s.clone(), false),
            crate::cell::CellValue::Number(n) => return (n.to_string(), true),
            crate::cell::CellValue::Boolean(b) => {
                return (if *b { "TRUE" } else { "FALSE" }.to_string(), false);
            }
            crate::cell::CellValue::Error(e) => return (e.to_string(), false),
            crate::cell::CellValue::Formula { cached, .. } => current = cached,
        }
    }
    (FALLBACK_FORMULA_VALUE.to_string(), false)
}

pub(super) fn truncate_text(text: &str, max_width_cells: u16) -> String {
    if max_width_cells == 0 {
        return String::new();
    }

    let take_n = usize::from(max_width_cells);
    if text.chars().count() <= take_n {
        text.to_string()
    } else {
        text.chars().take(take_n).collect()
    }
}

pub(super) fn text_width(text: &str) -> u16 {
    u16_from_usize(text.chars().count())
}

pub(super) fn right_aligned_start(span: HorizontalSpan) -> u16 {
    span.origin_x_cells.saturating_add(
        span.cell_width
            .saturating_sub(span.content_width.min(span.cell_width)),
    )
}

pub(super) fn usize_from_public_count(value: u64) -> usize {
    let clamped = value.min(u64::from(u16::MAX));
    match u16::try_from(clamped) {
        Ok(converted) => usize::from(converted),
        Err(_) => usize::from(u16::MAX),
    }
}

pub(super) fn usize_from_public_index(value: u64) -> Option<usize> {
    if value > u64::from(u16::MAX) {
        return None;
    }
    match u16::try_from(value) {
        Ok(converted) => Some(usize::from(converted)),
        Err(_) => None,
    }
}

pub(super) fn u16_from_usize(value: usize) -> u16 {
    let clamped = value.min(usize::from(u16::MAX));
    match u16::try_from(clamped) {
        Ok(converted) => converted,
        Err(_) => u16::MAX,
    }
}

pub(super) fn is_in_range(addr: crate::cell::CellAddr, range: crate::cell::CellRange) -> bool {
    let min_col = range.start.col.min(range.end.col);
    let max_col = range.start.col.max(range.end.col);
    let min_row = range.start.row.min(range.end.row);
    let max_row = range.start.row.max(range.end.row);

    addr.col >= min_col && addr.col <= max_col && addr.row >= min_row && addr.row <= max_row
}
