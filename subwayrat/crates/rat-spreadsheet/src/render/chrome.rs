//! Renderer-neutral spreadsheet chrome projection.
//!
//! This module is the pure core for formula/name bar labels, selection status,
//! header affordance discovery, and deterministic diagnostics. It does not read
//! terminal buffers and does not mutate spreadsheet state.

mod commands;
mod summary;
mod support;

pub use commands::{
    HeaderCommand, HeaderCommandIntent, HeaderCommandProjection, HeaderCommandRequest,
};

const FORMULA_TEXT_PREFIX: &str = "=";
const RANGE_LABEL_SEPARATOR: &str = ":";

/// Input geometry for projecting visible chrome affordances.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeaderGeometry {
    pub row_number_width_cells: u16,
    pub header_height_cells: u16,
}

/// Inputs that are independent of terminal rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectionRequest {
    pub width_cells: u16,
    pub viewport_rows: u16,
    pub header_geometry: Option<HeaderGeometry>,
}

impl ProjectionRequest {
    /// Builds a request from the visible grid area and optional header geometry.
    #[must_use]
    pub fn new(
        width_cells: u16,
        viewport_rows: u16,
        header_geometry: Option<HeaderGeometry>,
    ) -> Self {
        Self {
            width_cells,
            viewport_rows,
            header_geometry,
        }
    }
}

/// High-level chrome mode for the current state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Ready,
    Editing,
    Selecting,
}

/// Stable diagnostic code emitted by the projection core.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticCode {
    ActiveTargetOutOfBounds,
    SelectionOutOfBounds,
    TinyChromeArea,
    MissingHeaderGeometry,
    InvalidHeaderGeometry,
    NonFiniteNumber,
    ErrorValue,
    HeaderTargetOutOfBounds,
    HeaderResizeTooNarrow,
    UnsupportedHeaderCommand,
}

/// Deterministic projection diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub message: &'static str,
}

/// Visible header affordance kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderAffordanceKind {
    Column,
    Row,
}

/// Renderer-neutral row/column header affordance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderAffordance {
    pub kind: HeaderAffordanceKind,
    pub index: usize,
    pub label: String,
    pub frozen: bool,
}

/// Pure status summary for the active cell or selected range.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectionStatusSummary {
    pub total_cells: u64,
    pub non_empty_cells: u64,
    pub numeric_cells: u64,
    pub sum: f64,
    pub average: Option<f64>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub has_errors: bool,
    pub has_non_finite_numbers: bool,
}

impl SelectionStatusSummary {
    #[must_use]
    pub fn empty() -> Self {
        Self {
            total_cells: u64::default(),
            non_empty_cells: u64::default(),
            numeric_cells: u64::default(),
            sum: f64::default(),
            average: None,
            minimum: None,
            maximum: None,
            has_errors: false,
            has_non_finite_numbers: false,
        }
    }
}

/// Full renderer-neutral chrome projection.
#[derive(Debug, Clone, PartialEq)]
pub struct Projection {
    pub active_target_label: String,
    pub selected_range_label: Option<String>,
    pub raw_input_text: String,
    pub mode: Mode,
    pub active_column_has_validator: bool,
    pub status_summary: SelectionStatusSummary,
    pub column_headers: Vec<HeaderAffordance>,
    pub row_headers: Vec<HeaderAffordance>,
    pub diagnostics: Vec<Diagnostic>,
}

/// Projects a header command without mutating the spreadsheet.
#[must_use]
pub fn project_header_command(
    state: &super::model::SpreadsheetState,
    request: HeaderCommandRequest,
) -> HeaderCommandProjection {
    commands::project(state, request)
}

/// Projects spreadsheet chrome state without mutating the spreadsheet.
#[must_use]
pub fn project(state: &super::model::SpreadsheetState, request: ProjectionRequest) -> Projection {
    let active = state.cursor.position;
    let selection = crate::nav::get_selection(&state.cursor);
    let active_range = active_range(active, &selection);
    let mut diagnostics = support::collect(state, request, active, active_range);
    let status_summary = summary::summarize_range(&state.grid, active_range);
    diagnostics.extend(summary::status_diagnostics(&status_summary));
    let (column_headers, row_headers) = support::project_header_affordances(state, request);
    debug_assert!(status_invariants_hold(&status_summary));

    Projection {
        active_target_label: active.to_string(),
        selected_range_label: selected_range_label(&selection),
        raw_input_text: raw_input_text(state),
        mode: mode_for_state(state, &selection),
        active_column_has_validator: state.validators.contains_key(&u64_from_usize(active.col)),
        status_summary,
        column_headers,
        row_headers,
        diagnostics,
    }
}

fn active_range(
    active: crate::cell::CellAddr,
    selection: &crate::nav::Selection,
) -> crate::cell::CellRange {
    match selection {
        crate::nav::Selection::None => crate::cell::CellRange {
            start: active,
            end: active,
        },
        crate::nav::Selection::Range(range) => *range,
    }
}

fn selected_range_label(selection: &crate::nav::Selection) -> Option<String> {
    match selection {
        crate::nav::Selection::None => None,
        crate::nav::Selection::Range(range) => Some(range_label(*range)),
    }
}

fn range_label(range: crate::cell::CellRange) -> String {
    if range.start == range.end {
        range.start.to_string()
    } else {
        format!("{}{}{}", range.start, RANGE_LABEL_SEPARATOR, range.end)
    }
}

fn raw_input_text(state: &super::model::SpreadsheetState) -> String {
    if state.edit.editing {
        return state.edit.buffer.clone();
    }
    cell_raw_text(state.grid.get(state.cursor.position))
}

fn cell_raw_text(value: &crate::cell::CellValue) -> String {
    match value {
        crate::cell::CellValue::Formula { expr, .. } => format!("{FORMULA_TEXT_PREFIX}{expr}"),
        crate::cell::CellValue::Empty => String::new(),
        other => other.to_string(),
    }
}

fn mode_for_state(
    state: &super::model::SpreadsheetState,
    selection: &crate::nav::Selection,
) -> Mode {
    if state.edit.editing {
        Mode::Editing
    } else if matches!(selection, crate::nav::Selection::Range(_)) {
        Mode::Selecting
    } else {
        Mode::Ready
    }
}

fn status_invariants_hold(summary: &SelectionStatusSummary) -> bool {
    if summary.numeric_cells > summary.non_empty_cells {
        return false;
    }
    summary.non_empty_cells <= summary.total_cells
}

fn u64_from_usize(value: usize) -> u64 {
    match u64::try_from(value) {
        Ok(converted) => converted,
        Err(_) => u64::MAX,
    }
}
