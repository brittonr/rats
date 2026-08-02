//! Data table component for Dioxus with sorting, inline editing, column resize,
//! and row selection.

mod grid;
mod schema;
pub mod virtualization;

pub mod column {
    pub use super::schema::Column;
    pub use super::schema::SortDirection;
    pub use super::schema::SortState;
}

pub mod table {
    pub use super::grid::CellEdit;
    pub use super::grid::DataTable;
    pub use super::grid::DataTableProps;
}

pub use grid::DataTable;
pub use schema::Column;
pub use schema::SortDirection;
pub use schema::SortState;
