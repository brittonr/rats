//! Formula/name-bar action helpers.

const A1_COLUMN_RADIX: usize = 26;
const A1_INDEX_OFFSET: usize = 1;
const FIRST_COLUMN_LETTER: char = 'A';
const LAST_COLUMN_LETTER: char = 'Z';

pub(super) fn focus(state: &mut crate::render::SpreadsheetState) -> bool {
    super::core::start_edit(state, None)
}

pub(super) fn set_text(state: &mut crate::render::SpreadsheetState, input: String) -> bool {
    if !state.edit.editing {
        super::core::start_edit(state, None);
    }
    state.edit.start_edit(input);
    true
}

pub(super) fn set_target(state: &mut crate::render::SpreadsheetState, label: &str) -> bool {
    debug_assert!(state.grid.col_count() <= max_public_index());
    debug_assert!(state.grid.row_count() <= max_public_index());
    if state.edit.editing {
        super::core::commit_edit(state);
        if state.edit.editing {
            return false;
        }
    }
    let Some(addr) = parse_a1_label(label) else {
        return false;
    };
    if !addr_in_grid(state, addr) {
        return false;
    }
    crate::nav::clear_selection(&mut state.cursor);
    state.cursor.position = addr;
    state.scroll.ensure_visible(addr);
    true
}

fn parse_a1_label(label: &str) -> Option<crate::cell::CellAddr> {
    debug_assert!(A1_COLUMN_RADIX > A1_INDEX_OFFSET);
    debug_assert!(FIRST_COLUMN_LETTER <= LAST_COLUMN_LETTER);
    let trimmed = label.trim();
    let digit_start = trimmed
        .char_indices()
        .find(|(_, ch)| ch.is_ascii_digit())
        .map(|(index, _)| index)?;
    let (column_text, row_text) = trimmed.split_at(digit_start);
    if column_text.is_empty() || row_text.is_empty() {
        return None;
    }
    if !row_text.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let col = parse_a1_column(column_text)?;
    let row = row_text
        .parse::<usize>()
        .ok()?
        .checked_sub(A1_INDEX_OFFSET)?;
    Some(crate::cell::CellAddr { col, row })
}

fn parse_a1_column(column_text: &str) -> Option<usize> {
    let mut column = usize::default();
    for ch in column_text.chars() {
        let upper = ch.to_ascii_uppercase();
        if !(FIRST_COLUMN_LETTER..=LAST_COLUMN_LETTER).contains(&upper) {
            return None;
        }
        let digit = usize::try_from(column_digit(upper)).ok()?;
        column = column.checked_mul(A1_COLUMN_RADIX)?.checked_add(digit)?;
    }
    column.checked_sub(A1_INDEX_OFFSET)
}

fn column_digit(upper: char) -> u32 {
    debug_assert!((FIRST_COLUMN_LETTER..=LAST_COLUMN_LETTER).contains(&upper));
    u32::from(upper)
        .saturating_sub(u32::from(FIRST_COLUMN_LETTER))
        .saturating_add(u32_from_usize(A1_INDEX_OFFSET))
}

fn addr_in_grid(state: &crate::render::SpreadsheetState, addr: crate::cell::CellAddr) -> bool {
    if addr.col >= state.grid.col_count() {
        return false;
    }
    addr.row < state.grid.row_count()
}

fn u32_from_usize(value: usize) -> u32 {
    match u32::try_from(value) {
        Ok(converted) => converted,
        Err(_) => u32::MAX,
    }
}

fn max_public_index() -> usize {
    usize::from(u16::MAX)
}
