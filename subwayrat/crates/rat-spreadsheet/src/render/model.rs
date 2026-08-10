//! Spreadsheet renderer model and public configuration methods.

type StyleCallback =
    Box<dyn Fn(crate::cell::CellAddr, &crate::cell::CellValue) -> Option<ratatui::style::Style>>;
type ValidatorCallback = Box<dyn Fn(&str) -> Result<(), String>>;

/// One renderer-owned cell hit target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpreadsheetHitTarget {
    /// Physical terminal rectangle.
    pub area: ratatui::layout::Rect,
    /// Logical typed cell address.
    pub cell: crate::cell::CellAddr,
}

/// Renderer-owned state for use beside [`crate::SpreadsheetInteraction`].
///
/// The local pure interaction model does not contain these geometry,
/// measurement, style, callback, or scrolling facts.
pub struct SpreadsheetRendererState {
    /// Viewport scroll and visible measurements.
    pub scroll: crate::nav::ScrollState,
    /// Custom column widths.
    pub col_widths: Vec<u16>,
    /// Default column width.
    pub default_col_width: u16,
    /// Minimum column width.
    pub min_col_width: u16,
    /// Frozen row count.
    pub frozen_rows: crate::RowCount,
    /// Frozen column count.
    pub frozen_cols: crate::ColumnCount,
    /// Renderer style policy.
    pub style: super::theme::SpreadsheetStyle,
    /// Last renderer-owned hit map.
    pub hit_map: Vec<SpreadsheetHitTarget>,
    style_callback: Option<StyleCallback>,
}

impl SpreadsheetRendererState {
    /// Set a renderer-only per-cell style callback.
    pub fn set_style_callback(
        &mut self,
        callback: impl Fn(
            crate::cell::CellAddr,
            &crate::cell::CellValue,
        ) -> Option<ratatui::style::Style>
        + 'static,
    ) {
        self.style_callback = Some(Box::new(callback));
    }

    /// Evaluate renderer-only style policy.
    #[must_use]
    pub fn cell_style(
        &self,
        address: crate::cell::CellAddr,
        value: &crate::cell::CellValue,
    ) -> Option<ratatui::style::Style> {
        self.style_callback
            .as_ref()
            .and_then(|callback| callback(address, value))
    }
}

impl Default for SpreadsheetRendererState {
    fn default() -> Self {
        Self {
            scroll: crate::nav::ScrollState::new(),
            col_widths: Vec::new(),
            default_col_width: super::core::DEFAULT_COLUMN_WIDTH,
            min_col_width: super::core::MIN_COLUMN_WIDTH,
            frozen_rows: crate::RowCount::ZERO,
            frozen_cols: crate::ColumnCount::ZERO,
            style: super::theme::SpreadsheetStyle::default(),
            hit_map: Vec::new(),
            style_callback: None,
        }
    }
}

/// Complete compatibility spreadsheet state containing all mutable data.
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
    pub validators: std::collections::HashMap<crate::ColumnIndex, ValidatorCallback>,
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
    pub frozen_rows: crate::RowCount,
    /// Number of frozen columns
    pub frozen_cols: crate::ColumnCount,
    /// Optional per-cell styling callback
    pub style_callback: Option<StyleCallback>,
}

impl SpreadsheetState {
    /// Create a new spreadsheet state
    pub fn new(cols: crate::ColumnCount, rows: crate::RowCount) -> Self {
        Self {
            grid: crate::cell::Grid::new(cols, rows),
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
            frozen_rows: crate::RowCount::ZERO,
            frozen_cols: crate::ColumnCount::ZERO,
            style_callback: None,
        }
    }

    /// Construct from checked external zero-based counts.
    pub fn from_zero_based_u64(cols: u64, rows: u64) -> Result<Self, crate::CoordinateError> {
        Ok(Self::new(
            crate::ColumnCount::try_from(cols)?,
            crate::RowCount::try_from(rows)?,
        ))
    }

    /// Get the width of a specific column.
    pub fn col_width(&self, column: crate::ColumnIndex) -> u16 {
        self.col_width_at(column)
    }

    /// Set the width of a specific column.
    pub fn set_col_width(&mut self, column: crate::ColumnIndex, width: u16) {
        self.set_col_width_at(column, width);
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
        column: crate::ColumnIndex,
        f: impl Fn(&str) -> Result<(), String> + 'static,
    ) {
        self.validators.insert(column, Box::new(f));
    }

    /// Validate input for a logical column index.
    pub(crate) fn validate_input(
        &self,
        column: crate::ColumnIndex,
        input: &str,
    ) -> Result<(), String> {
        match self.validators.get(&column) {
            Some(validator) => validator(input),
            None => Ok(()),
        }
    }

    pub(super) fn col_width_at(&self, column: crate::ColumnIndex) -> u16 {
        self.col_widths
            .get(column.host())
            .copied()
            .unwrap_or(self.default_col_width)
            .max(self.min_col_width)
    }

    fn set_col_width_at(&mut self, column: crate::ColumnIndex, width: u16) {
        if let Some(required_len) = column.host().checked_add(1) {
            if self.col_widths.len() < required_len {
                self.col_widths.resize(required_len, self.default_col_width);
            }
            self.col_widths[column.host()] = width.max(self.min_col_width);
        }
    }
}
