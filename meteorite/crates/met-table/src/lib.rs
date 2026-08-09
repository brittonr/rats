//! Data table component for Dioxus with sorting, inline editing, column resize,
//! and row selection.

mod browser_fixture;
pub mod edit_session;
mod grid;
mod schema;
pub mod virtualization;

pub mod column {
    pub use super::schema::Column;
    pub use super::schema::SortDirection;
    pub use super::schema::SortState;
}

pub mod table {
    pub use super::edit_session::CellEditProposed;
    pub use super::edit_session::TableColumnId;
    pub use super::edit_session::TableEditDiagnostic;
    pub use super::edit_session::TableEditMessage;
    pub use super::edit_session::TableEditModel;
    pub use super::edit_session::TableEditPolicy;
    pub use super::edit_session::TableEditSnapshot;
    pub use super::edit_session::TableEditState;
    pub use super::edit_session::TableEditTarget;
    pub use super::edit_session::TableGeneration;
    pub use super::edit_session::TableRowId;
    pub use super::grid::CellDraft;
    pub use super::grid::CellEdit;
    pub use super::grid::DataTable;
    pub use super::grid::DataTableProps;
    pub use super::grid::TableColumnIndex;
    pub use super::grid::TableRowIndex;
}

pub use browser_fixture::BrowserTableEditFixture;
pub use edit_session::CellEditProposed;
pub use edit_session::TableColumnId;
pub use edit_session::TableEditDiagnostic;
pub use edit_session::TableEditMessage;
pub use edit_session::TableEditModel;
pub use edit_session::TableEditPolicy;
pub use edit_session::TableEditSnapshot;
pub use edit_session::TableEditState;
pub use edit_session::TableEditTarget;
pub use edit_session::TableGeneration;
pub use edit_session::TableRowId;
pub use grid::DataTable;
pub use grid::TableColumnIndex;
pub use grid::TableRowIndex;
pub use schema::Column;
pub use schema::SortDirection;
pub use schema::SortState;
