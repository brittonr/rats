mod clipboard;
mod editing;
#[path = "formula/bar.rs"]
mod formula;
mod formulas;
mod movement;

const GRID_COLS: u64 = 5;
const GRID_ROWS: u64 = 5;
const GRID_ROWS_USIZE: usize = 5;
const COL_A: usize = 0;
const COL_B: usize = 1;
const COL_C: usize = 2;
const COL_D: usize = 3;
const ROW_ONE: usize = 0;
const ROW_TWO: usize = 1;
const ROW_THREE: usize = 2;
const ROW_FOUR: usize = 3;

fn new_state() -> crate::render::SpreadsheetState {
    crate::render::SpreadsheetState::from_zero_based_u64(GRID_COLS, GRID_ROWS)
        .expect("test dimensions")
}

fn new_clipboard() -> super::Clipboard {
    super::Clipboard::default()
}

fn dispatch(
    state: &mut crate::render::SpreadsheetState,
    action: super::Action,
    clipboard: &mut super::Clipboard,
) -> bool {
    super::handle_action(state, action, clipboard)
}

fn type_text(
    state: &mut crate::render::SpreadsheetState,
    clipboard: &mut super::Clipboard,
    input: &str,
) {
    for ch in input.chars() {
        dispatch(state, super::Action::TypeChar(ch), clipboard);
    }
}
