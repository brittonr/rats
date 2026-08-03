//! Event action and clipboard data types.

/// Actions the spreadsheet can perform in response to input.
pub enum Action {
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    MoveHome,
    MoveEnd,
    MoveHomeAll,
    MoveEndAll,
    PageUp,
    PageDown,
    Tab,
    TabBack,
    /// Start or continue editing - if a character is provided, begin typing.
    EnterEdit(Option<char>),
    /// Focus the formula bar for the active cell using the current raw cell text.
    FocusFormulaBar,
    /// Replace the formula bar edit buffer for the active cell.
    SetFormulaBarText(String),
    /// Move the name-box target to an A1 label when it is valid and in-bounds.
    SetFormulaBarTarget(String),
    /// Commit the current edit.
    CommitEdit,
    /// Cancel the current edit.
    CancelEdit,
    /// Undo last edit.
    Undo,
    /// Copy selected range.
    Copy,
    /// Paste from clipboard.
    Paste,
    /// Begin selection (Shift held).
    StartSelection,
    /// Clear selection.
    ClearSelection,
    /// Mouse click at grid position.
    ClickCell(crate::cell::CellAddr),
    /// Delete cell content.
    DeleteContent,
    /// Type a character in edit mode.
    TypeChar(char),
    /// Backspace in edit mode.
    Backspace,
    /// Delete forward in edit mode.
    Delete,
    /// Move edit cursor left.
    EditCursorLeft,
    /// Move edit cursor right.
    EditCursorRight,
}

/// Clipboard holding copied cell values.
#[derive(Debug, Clone, Default)]
pub struct Clipboard {
    /// Copied cells as (relative_col, relative_row, value).
    pub(crate) cells: Vec<(crate::ColumnCount, crate::RowCount, crate::cell::CellValue)>,
    /// Width of copied region.
    pub(crate) width: crate::ColumnCount,
    /// Height of copied region.
    pub(crate) height: crate::RowCount,
}
