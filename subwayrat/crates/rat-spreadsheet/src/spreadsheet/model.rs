//! Cell model: addressing, value types, and grid storage.
//!
//! This module provides the core data types for the spreadsheet:
//! - [`CellAddr`] for A1-style cell addressing
//! - [`CellRange`] for rectangular cell ranges
//! - [`CellValue`] for cell content (text, numbers, formulas, etc.)
//! - [`Grid`] for the underlying 2D cell storage

pub use crate::address::CellAddr;

#[derive(Debug, Clone, PartialEq)]
pub enum CellError {
    DivByZero,
    ValueError,
    CycleError,
    RefError,
    ParseError,
}

impl std::fmt::Display for CellError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let code = match self {
            CellError::DivByZero => "#DIV/0!",
            CellError::ValueError => "#VALUE!",
            CellError::CycleError => "#CYCLE!",
            CellError::RefError => "#REF!",
            CellError::ParseError => "#PARSE!",
        };
        write!(formatter, "{}", code)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum CellValue {
    Empty,
    Text(String),
    Number(f64),
    Boolean(bool),
    Error(CellError),
    Formula {
        expr: String,
        cached: Box<CellValue>,
    },
}

impl std::fmt::Display for CellValue {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CellValue::Empty => write!(formatter, ""),
            CellValue::Text(s) => write!(formatter, "{}", s),
            CellValue::Number(n) => write!(formatter, "{}", n),
            CellValue::Boolean(b) => {
                write!(formatter, "{}", if *b { "TRUE" } else { "FALSE" })
            }
            CellValue::Error(e) => write!(formatter, "{}", e),
            CellValue::Formula { cached, .. } => write!(formatter, "{}", cached),
        }
    }
}

pub struct Grid {
    cells: Vec<Vec<CellValue>>,
    empty: CellValue,
}

impl Grid {
    pub fn new(cols: crate::ColumnCount, rows: crate::RowCount) -> Self {
        let cells = vec![vec![CellValue::Empty; cols.host()]; rows.host()];
        Grid {
            cells,
            empty: CellValue::Empty,
        }
    }

    pub fn get(&self, addr: CellAddr) -> &CellValue {
        if addr.row().host() >= self.cells.len()
            || (addr.row().host() < self.cells.len()
                && addr.column().host() >= self.cells[addr.row().host()].len())
        {
            &self.empty
        } else {
            &self.cells[addr.row().host()][addr.column().host()]
        }
    }

    pub fn set(&mut self, addr: CellAddr, value: CellValue) {
        // Calculate current column count before adding rows.
        let current_cols = self.cells.iter().map(Vec::len).max().unwrap_or(0);

        // Grow rows if needed. New rows start as wide as the grid, so a column
        // inside the current width is still in range below.
        while addr.row().host() >= self.cells.len() {
            self.cells.push(vec![CellValue::Empty; current_cols]);
        }

        // Grow columns if needed
        if addr.column().host() >= current_cols {
            let Some(new_cols) = addr.column().host().checked_add(1) else {
                return;
            };
            for row in &mut self.cells {
                row.resize(new_cols, CellValue::Empty);
            }
        }

        self.cells[addr.row().host()][addr.column().host()] = value;
    }

    pub fn row_count(&self) -> crate::RowCount {
        crate::RowCount::from_host(self.cells.len())
    }

    pub fn col_count(&self) -> crate::ColumnCount {
        crate::ColumnCount::from_host(self.cells.iter().map(Vec::len).max().unwrap_or(0))
    }

    pub fn clear(&mut self) {
        self.cells.clear();
    }
}

impl crate::formula::Grid for Grid {
    fn get(&self, addr: CellAddr) -> &CellValue {
        self.get(addr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_celladdr_parsing() {
        assert_eq!("A1".parse::<CellAddr>().unwrap(), CellAddr::from_host(0, 0));
        assert_eq!("B3".parse::<CellAddr>().unwrap(), CellAddr::from_host(1, 2));
        assert_eq!(
            "AA1".parse::<CellAddr>().unwrap(),
            CellAddr::from_host(26, 0)
        );
        assert_eq!(
            "Z1".parse::<CellAddr>().unwrap(),
            CellAddr::from_host(25, 0)
        );

        // Invalid cases
        assert!("123".parse::<CellAddr>().is_err());
        assert!("".parse::<CellAddr>().is_err());
        assert!("1A".parse::<CellAddr>().is_err());
    }

    #[test]
    fn test_celladdr_display_roundtrip() {
        let cases = vec![
            CellAddr::from_host(0, 0),   // A1
            CellAddr::from_host(1, 2),   // B3
            CellAddr::from_host(26, 0),  // AA1
            CellAddr::from_host(25, 0),  // Z1
            CellAddr::from_host(51, 99), // AZ100
        ];

        for addr in cases {
            let display = addr.to_string();
            let parsed = display.parse::<CellAddr>().unwrap();
            assert_eq!(addr, parsed, "Failed roundtrip for {}", display);
        }
    }

    #[test]
    fn test_cellrange_iteration() {
        let range = crate::CellRange::new(
            CellAddr::from_host(0, 0), // A1
            CellAddr::from_host(1, 1), // B2
        );

        let cells: Vec<CellAddr> = range.into_iter().collect();
        assert_eq!(
            cells,
            vec![
                CellAddr::from_host(0, 0), // A1
                CellAddr::from_host(1, 0), // B1
                CellAddr::from_host(0, 1), // A2
                CellAddr::from_host(1, 1), // B2
            ]
        );
    }

    #[test]
    fn test_range_with_one_address() {
        let range = crate::CellRange::new(CellAddr::from_host(0, 0), CellAddr::from_host(0, 0));

        let cells: Vec<CellAddr> = range.into_iter().collect();
        assert_eq!(cells, vec![CellAddr::from_host(0, 0)]);
    }

    #[test]
    fn test_grid_new() {
        let grid = Grid::new(
            crate::ColumnCount::from_host(3),
            crate::RowCount::from_host(2),
        );
        assert_eq!(grid.row_count().host(), 2);
        assert_eq!(grid.col_count().host(), 3);
    }

    #[test]
    fn test_grid_get_set() {
        let mut grid = Grid::new(
            crate::ColumnCount::from_host(2),
            crate::RowCount::from_host(2),
        );

        let addr = CellAddr::from_host(0, 0);
        assert_eq!(grid.get(addr), &CellValue::Empty);

        grid.set(addr, CellValue::Number(42.0));
        assert_eq!(grid.get(addr), &CellValue::Number(42.0));
    }

    #[test]
    fn test_grid_dynamic_growth() {
        let mut grid = Grid::new(
            crate::ColumnCount::from_host(1),
            crate::RowCount::from_host(1),
        );

        let addr = CellAddr::from_host(5, 3);
        grid.set(addr, CellValue::Text("test".to_string()));

        assert_eq!(grid.row_count().host(), 4);
        assert_eq!(grid.col_count().host(), 6);
        assert_eq!(grid.get(addr), &CellValue::Text("test".to_string()));
    }

    #[test]
    fn test_grid_growth_by_rows_within_current_width() {
        let mut grid = Grid::new(
            crate::ColumnCount::from_host(3),
            crate::RowCount::from_host(2),
        );

        // The column is inside the current width, so only rows are added.
        let addr = CellAddr::from_host(0, 5);
        grid.set(addr, CellValue::Number(1.0));

        assert_eq!(grid.row_count().host(), 6);
        assert_eq!(grid.col_count().host(), 3);
        assert_eq!(grid.get(addr), &CellValue::Number(1.0));
    }

    #[test]
    fn test_grid_out_of_bounds_get() {
        let grid = Grid::new(
            crate::ColumnCount::from_host(2),
            crate::RowCount::from_host(2),
        );
        let addr = CellAddr::from_host(10, 10);
        assert_eq!(grid.get(addr), &CellValue::Empty);
    }

    #[test]
    fn test_grid_clear() {
        let mut grid = Grid::new(
            crate::ColumnCount::from_host(2),
            crate::RowCount::from_host(2),
        );
        grid.set(CellAddr::from_host(0, 0), CellValue::Number(42.0));

        grid.clear();
        assert_eq!(grid.row_count().host(), 0);
        assert_eq!(grid.col_count().host(), 0);
    }

    #[test]
    fn test_cellvalue_display() {
        assert_eq!(CellValue::Empty.to_string(), "");
        assert_eq!(CellValue::Text("hello".to_string()).to_string(), "hello");
        assert_eq!(CellValue::Number(42.5).to_string(), "42.5");
        assert_eq!(CellValue::Boolean(true).to_string(), "TRUE");
        assert_eq!(CellValue::Boolean(false).to_string(), "FALSE");
        assert_eq!(
            CellValue::Error(CellError::DivByZero).to_string(),
            "#DIV/0!"
        );

        let formula = CellValue::Formula {
            expr: "=A1+B1".to_string(),
            cached: Box::new(CellValue::Number(10.0)),
        };
        assert_eq!(formula.to_string(), "10");
    }
}
