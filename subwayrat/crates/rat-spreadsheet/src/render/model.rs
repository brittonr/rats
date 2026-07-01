//! Spreadsheet renderer model and public configuration methods.

type StyleCallback =
    Box<dyn Fn(crate::cell::CellAddr, &crate::cell::CellValue) -> Option<ratatui::style::Style>>;
type ValidatorCallback = Box<dyn Fn(&str) -> Result<(), String>>;

fn u64_from_usize(value: usize) -> u64 {
    match u64::try_from(value) {
        Ok(converted) => converted,
        Err(_) => u64::MAX,
    }
}

/// Complete spreadsheet state containing all mutable data
pub struct SpreadsheetState {
    /// The data grid
    pub grid: crate::cell::Grid,
    /// Edit state for cell editing
    pub edit: crate::edit_state::EditState,
    /// Dependency graph for formula recalculation
    pub dep_graph: crate::formula::DependencyGraph,
    /// Function registry for formula evaluation
    pub fn_registry: crate::formula::FunctionRegistry,
    /// Simple undo - last changed cell and its previous value
    pub last_undo: Option<(crate::cell::CellAddr, crate::cell::CellValue)>,
    /// Per-column validation callbacks
    pub validators: std::collections::HashMap<u64, ValidatorCallback>,
    /// Cursor navigation state
    pub cursor: crate::nav::CursorState,
    /// Scroll state for viewport
    pub scroll: crate::nav::ScrollState,
    /// Custom column widths
    pub col_widths: Vec<u16>,
    /// Default column width
    pub default_col_width: u16,
    /// Minimum column width
    pub min_col_width: u16,
    /// Number of frozen rows
    pub frozen_rows: u64,
    /// Number of frozen columns
    pub frozen_cols: u64,
    /// Optional per-cell styling callback
    pub style_callback: Option<StyleCallback>,
}

impl SpreadsheetState {
    /// Create a new spreadsheet state
    pub fn new(cols: u64, rows: u64) -> Self {
        Self {
            grid: crate::cell::Grid::new(
                super::core::usize_from_public_count(cols),
                super::core::usize_from_public_count(rows),
            ),
            edit: crate::edit_state::EditState::new(),
            dep_graph: crate::formula::DependencyGraph::new(),
            fn_registry: crate::formula::FunctionRegistry::new(),
            last_undo: None,
            validators: std::collections::HashMap::new(),
            cursor: crate::nav::CursorState::new(),
            scroll: crate::nav::ScrollState::new(),
            col_widths: Vec::new(),
            default_col_width: super::core::DEFAULT_COLUMN_WIDTH,
            min_col_width: super::core::MIN_COLUMN_WIDTH,
            frozen_rows: u64::default(),
            frozen_cols: u64::default(),
            style_callback: None,
        }
    }

    /// Get the width of a specific column
    pub fn col_width(&self, col: u64) -> u16 {
        let Some(col_index) = super::core::usize_from_public_index(col) else {
            return self.default_col_width.max(self.min_col_width);
        };
        self.col_width_at(col_index)
    }

    /// Set the width of a specific column
    pub fn set_col_width(&mut self, col: u64, width: u16) {
        let Some(col_index) = super::core::usize_from_public_index(col) else {
            return;
        };
        self.set_col_width_at(col_index, width);
    }

    /// Set a styling callback for per-cell styling
    pub fn set_style_callback(
        &mut self,
        f: impl Fn(crate::cell::CellAddr, &crate::cell::CellValue) -> Option<ratatui::style::Style>
        + 'static,
    ) {
        self.style_callback = Some(Box::new(f));
    }

    /// Register a validation callback for a column.
    pub fn set_column_validator(
        &mut self,
        col: u64,
        f: impl Fn(&str) -> Result<(), String> + 'static,
    ) {
        self.validators.insert(col, Box::new(f));
    }

    /// Validate input for a given internal column index.
    pub(crate) fn validate_input(&self, col: usize, input: &str) -> Result<(), String> {
        match self.validators.get(&u64_from_usize(col)) {
            Some(validator) => validator(input),
            None => Ok(()),
        }
    }

    pub(super) fn col_width_at(&self, col: usize) -> u16 {
        self.col_widths
            .get(col)
            .copied()
            .unwrap_or(self.default_col_width)
            .max(self.min_col_width)
    }

    fn set_col_width_at(&mut self, col: usize, width: u16) {
        let required_len = col.saturating_add(1);
        if self.col_widths.len() < required_len {
            self.col_widths.resize(required_len, self.default_col_width);
        }
        self.col_widths[col] = width.max(self.min_col_width);
    }
}
