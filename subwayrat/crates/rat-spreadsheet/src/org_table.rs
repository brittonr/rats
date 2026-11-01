//! Org pipe-table adapter: parse/serialize org tables to/from Grid.
//!
//! Gated behind the `org-compat` feature flag.

use crate::cell::{CellAddr, CellValue, Grid};
use unicode_width::UnicodeWidthStr;

/// Error during org table parsing.
#[derive(Debug, Clone)]
pub struct ParseError(pub String);

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "org table parse error: {}", self.0)
    }
}

/// Parse an org-mode pipe table into a Grid.
///
/// Data rows (`| a | b |`) map to grid cells. Separator rows (`|---+---|`) are
/// skipped. Leading/trailing whitespace in cells is trimmed. Numeric-looking
/// cells become `CellValue::Number`. Every cell between the outer pipes is kept,
/// so a blank first column and the blank cell in `| a || c |` both survive.
pub fn from_org_table(text: &str) -> Result<Grid, ParseError> {
    let mut rows: Vec<Vec<CellValue>> = Vec::new();

    for line in text.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            continue; // ignore non-table lines
        }
        // Check if separator row
        if is_separator_row(trimmed) {
            continue;
        }
        // Parse data row. Exactly the outer pipes delimit the row: every segment between them is
        // a cell, including a zero-width one, so `|  | a |` keeps its empty first column and
        // `| a || c |` keeps the empty cell between the adjacent pipes.
        let without_prefix = trimmed.strip_prefix('|').unwrap_or(trimmed);
        let inner = without_prefix.strip_suffix('|').unwrap_or(without_prefix);
        let cells: Vec<CellValue> = inner
            .split('|')
            .map(|s| {
                let t = s.trim();
                if t.is_empty() {
                    CellValue::Empty
                } else if let Some(n) = t.parse::<f64>().ok().filter(|n| n.is_finite()) {
                    CellValue::Number(n)
                } else {
                    CellValue::Text(t.to_string())
                }
            })
            .collect();
        rows.push(cells);
    }

    if rows.is_empty() {
        return Ok(Grid::new(
            crate::ColumnCount::from_host(0),
            crate::RowCount::from_host(0),
        ));
    }

    let max_cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let num_rows = rows.len();
    let mut grid = Grid::new(
        crate::ColumnCount::from_host(max_cols),
        crate::RowCount::from_host(num_rows),
    );

    for (ri, row) in rows.iter().enumerate() {
        for (ci, cell) in row.iter().enumerate() {
            grid.set(CellAddr::from_host(ci, ri), cell.clone());
        }
    }

    Ok(grid)
}

fn is_separator_row(line: &str) -> bool {
    let inner = line.trim_start_matches('|').trim_end_matches('|');
    !inner.is_empty() && inner.chars().all(|c| c == '-' || c == '+' || c == ' ')
}

/// Serialize a Grid to org pipe-table format.
///
/// Columns are padded to equal width. Numbers are right-aligned. A separator
/// row is inserted after the first row (header).
pub fn to_org_table(grid: &Grid) -> String {
    let rows = grid.row_count().host();
    let cols = grid.col_count().host();
    if rows == 0 || cols == 0 {
        return String::new();
    }

    // Compute column widths
    let mut col_widths = vec![1usize; cols];
    let mut is_numeric_col = vec![true; cols];
    for r in 0..rows {
        for c in 0..cols {
            let cell = grid.get(CellAddr::from_host(c, r));
            let text = cell.to_string();
            // Widths are display cells: a wide character occupies two columns even though it is
            // one character and several bytes.
            col_widths[c] = col_widths[c].max(UnicodeWidthStr::width(text.as_str()));
            if !matches!(cell, CellValue::Number(_) | CellValue::Empty) {
                is_numeric_col[c] = false;
            }
        }
    }

    let mut lines = Vec::new();
    for r in 0..rows {
        let mut parts = Vec::new();
        for c in 0..cols {
            let cell = grid.get(CellAddr::from_host(c, r));
            let text = cell.to_string();
            let w = col_widths[c];
            let padding = w.saturating_sub(UnicodeWidthStr::width(text.as_str()));
            let padded = if is_numeric_col[c] {
                format!("{}{}", " ".repeat(padding), text)
            } else {
                format!("{}{}", text, " ".repeat(padding))
            };
            parts.push(padded);
        }
        lines.push(format!("| {} |", parts.join(" | ")));

        // Insert separator after header row
        if r == 0 {
            let sep_parts: Vec<String> = col_widths.iter().map(|&w| "-".repeat(w)).collect();
            lines.push(format!(
                "|{}|",
                sep_parts
                    .iter()
                    .map(|s| format!("-{}-", s))
                    .collect::<Vec<_>>()
                    .join("+")
            ));
        }
    }

    lines.join("\n")
}

/// Translate an org-style column formula to spreadsheet A1 syntax.
///
/// - `$1` → column `A` (for current row context)
/// - `$2` → column `B`
/// - `@2$3` → `C2`
/// - `vsum($1..$3)` → `SUM(A{row}:C{row})`
/// - `vmean($1..$3)` → `AVG(A{row}:C{row})` (the crate registers `AVG`, not `AVERAGE`)
/// - `..` ranges become `:` ranges, which is what the formula parser accepts
/// - A1-style formulas pass through unchanged
pub fn translate_formula(org_formula: &str, current_row: usize) -> String {
    let s = org_formula.trim();
    // If it starts with = and uses A1-style, passthrough
    if s.starts_with('=') {
        return s.to_string();
    }

    let mut result = s.to_string();

    // Handle vsum/vmean
    result = result.replace("vsum", "SUM").replace("vmean", "AVG");

    // Handle @R$C cell references
    let re_cell = |s: &str| -> String {
        let out = s.to_string();
        // Simple pattern: @N$M → column_letter(M)N
        let mut i = 0;
        let chars: Vec<char> = out.chars().collect();
        let mut new = String::new();
        while i < chars.len() {
            if chars[i] == '@' {
                let start = i;
                // Parse row number
                i += 1;
                let mut row_s = String::new();
                while i < chars.len() && chars[i].is_ascii_digit() {
                    row_s.push(chars[i]);
                    i += 1;
                }
                if i < chars.len() && chars[i] == '$' {
                    i += 1;
                    let mut col_s = String::new();
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        col_s.push(chars[i]);
                        i += 1;
                    }
                    if let (Ok(row), Ok(col)) = (row_s.parse::<usize>(), col_s.parse::<usize>())
                        && let Some(letters) = col_letter(col)
                    {
                        new.push_str(&format!("{letters}{row}"));
                        continue;
                    }
                }
                // A reference this translator cannot read is left exactly as the caller wrote it.
                new.extend(chars[start..i].iter());
            } else if chars[i] == '$' {
                // Column-only reference: $N → column_letter(N){current_row+1}
                let start = i;
                i += 1;
                let mut col_s = String::new();
                while i < chars.len() && chars[i].is_ascii_digit() {
                    col_s.push(chars[i]);
                    i += 1;
                }
                if let Some(letters) = col_s.parse::<usize>().ok().and_then(col_letter) {
                    new.push_str(&format!("{letters}{}", current_row + 1));
                } else {
                    new.extend(chars[start..i].iter());
                }
            } else {
                new.push(chars[i]);
                i += 1;
            }
        }
        new
    };

    // Org writes ranges as `A1..A3`; the formula grammar spells them `A1:A3`.
    re_cell(&result).replace("..", ":")
}

/// Convert a 1-indexed column number to its letters: 1→A, 26→Z, 27→AA, 703→AAA.
///
/// Returns `None` for column 0, which names no column.
fn col_letter(n: usize) -> Option<String> {
    let mut remaining = n;
    let mut letters = Vec::new();
    while remaining > 0 {
        let remainder = (remaining - 1) % 26;
        letters.push((b'A' + u8::try_from(remainder).expect("remainder is below 26")) as char);
        remaining = (remaining - 1) / 26;
    }
    letters.reverse();
    (!letters.is_empty()).then(|| letters.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_simple_table() {
        let input = "| Name | Age |\n|------+-----|\n| Alice | 30 |\n| Bob | 25 |";
        let grid = from_org_table(input).unwrap();
        assert_eq!(grid.row_count().host(), 3);
        assert_eq!(grid.col_count().host(), 2);
        assert_eq!(grid.get(CellAddr::from_host(0, 0)).to_string(), "Name");
        assert_eq!(grid.get(CellAddr::from_host(1, 2)).to_string(), "25");
    }

    #[test]
    fn parse_numeric_detection() {
        let input = "| x |\n| 42 |\n| 3.14 |";
        let grid = from_org_table(input).unwrap();
        assert!(matches!(grid.get(CellAddr::from_host(0, 1 )), CellValue::Number(n) if *n == 42.0));
        let expected = 314_f64 / 100_f64;
        assert!(
            matches!(grid.get(CellAddr::from_host(0, 2 )), CellValue::Number(n) if (*n - expected).abs() < 0.001)
        );
    }

    #[test]
    fn parse_empty_cells() {
        let input = "| a |  | c |";
        let grid = from_org_table(input).unwrap();
        assert_eq!(grid.col_count().host(), 3);
        assert!(matches!(
            grid.get(CellAddr::from_host(1, 0)),
            CellValue::Empty
        ));
    }

    #[test]
    fn parse_keeps_an_empty_first_column() {
        // The first cell is blank; only the outer pipes delimit the row.
        let grid = from_org_table("|  | a |\n|  | b |").unwrap();
        assert_eq!(grid.col_count().host(), 2);
        assert_eq!(grid.row_count().host(), 2);
        assert!(matches!(
            grid.get(CellAddr::from_host(0, 0)),
            CellValue::Empty
        ));
        assert_eq!(grid.get(CellAddr::from_host(1, 0)).to_string(), "a");
    }

    #[test]
    fn parse_keeps_the_cell_between_adjacent_pipes() {
        let grid = from_org_table("| a || c |").unwrap();
        assert_eq!(grid.col_count().host(), 3);
        assert_eq!(grid.get(CellAddr::from_host(0, 0)).to_string(), "a");
        assert!(matches!(
            grid.get(CellAddr::from_host(1, 0)),
            CellValue::Empty
        ));
        assert_eq!(grid.get(CellAddr::from_host(2, 0)).to_string(), "c");
    }

    #[test]
    fn serialized_rows_align_wide_characters_by_display_width() {
        let mut grid = Grid::new(
            crate::ColumnCount::from_host(2),
            crate::RowCount::from_host(2),
        );
        grid.set(CellAddr::from_host(0, 0), CellValue::Text("中".into()));
        grid.set(CellAddr::from_host(1, 0), CellValue::Text("x".into()));
        grid.set(CellAddr::from_host(0, 1), CellValue::Text("ab".into()));
        grid.set(CellAddr::from_host(1, 1), CellValue::Text("y".into()));

        let text = to_org_table(&grid);
        let widths: Vec<usize> = text
            .lines()
            .map(|line| UnicodeWidthStr::width(line))
            .collect();
        assert!(
            widths.windows(2).all(|pair| pair[0] == pair[1]),
            "{text:?} {widths:?}"
        );
    }

    #[test]
    fn non_finite_number_words_stay_text() {
        let grid = from_org_table("| NaN | inf | -inf | infinity | 5 |").unwrap();
        for column in 0..4 {
            assert!(
                matches!(grid.get(CellAddr::from_host(column, 0)), CellValue::Text(_)),
                "column {column} became {:?}",
                grid.get(CellAddr::from_host(column, 0))
            );
        }
        assert_eq!(grid.get(CellAddr::from_host(4, 0)), &CellValue::Number(5.0));
    }

    #[test]
    fn serialize_roundtrip_keeps_an_empty_leading_column() {
        let mut grid = Grid::new(
            crate::ColumnCount::from_host(3),
            crate::RowCount::from_host(2),
        );
        grid.set(CellAddr::from_host(1, 0), CellValue::Text("name".into()));
        grid.set(CellAddr::from_host(2, 0), CellValue::Number(7.0));
        grid.set(CellAddr::from_host(0, 1), CellValue::Number(3.0));
        grid.set(CellAddr::from_host(2, 1), CellValue::Text("tail".into()));

        let text = to_org_table(&grid);
        let parsed = from_org_table(&text).unwrap();
        assert_eq!(parsed.col_count().host(), grid.col_count().host(), "{text}");
        assert_eq!(parsed.row_count().host(), grid.row_count().host(), "{text}");
        for row in 0..grid.row_count().host() {
            for column in 0..grid.col_count().host() {
                let address = CellAddr::from_host(column, row);
                assert_eq!(
                    parsed.get(address),
                    grid.get(address),
                    "{text} at {column},{row}"
                );
            }
        }
    }

    #[test]
    fn serialize_roundtrip() {
        let input = "| Name  | Age |\n|-------+-----|\n| Alice |  30 |\n| Bob   |  25 |";
        let grid = from_org_table(input).unwrap();
        let output = to_org_table(&grid);
        // Re-parse the output
        let grid2 = from_org_table(&output).unwrap();
        assert_eq!(grid2.row_count().host(), grid.row_count().host());
        assert_eq!(grid2.col_count().host(), grid.col_count().host());
        for r in 0..grid.row_count().host() {
            for c in 0..grid.col_count().host() {
                let addr = CellAddr::from_host(c, r);
                assert_eq!(grid.get(addr).to_string(), grid2.get(addr).to_string());
            }
        }
    }

    #[test]
    fn empty_grid_serializes_empty() {
        let grid = Grid::new(
            crate::ColumnCount::from_host(0),
            crate::RowCount::from_host(0),
        );
        assert_eq!(to_org_table(&grid), "");
    }

    #[test]
    fn translate_column_ref() {
        // $1 + $2 on row 3 (0-indexed) → A4 + B4
        assert_eq!(translate_formula("$1 + $2", 3), "A4 + B4");
    }

    #[test]
    fn translate_cell_ref() {
        assert_eq!(translate_formula("@2$3", 0), "C2");
    }

    #[test]
    fn translated_vertical_sum_evaluates() {
        let mut grid = Grid::new(
            crate::ColumnCount::from_host(2),
            crate::RowCount::from_host(4),
        );
        for row in 0..3 {
            grid.set(
                CellAddr::from_host(0, row),
                CellValue::Number((row + 1) as f64),
            );
        }
        let translated = translate_formula("vsum(@1$1..@3$1)", 3);
        assert_eq!(translated, "SUM(A1:A3)");
        let expression =
            super::super::formula::parse(&translated).expect("translated formula parses");
        assert_eq!(
            super::super::formula::evaluate(&expression, &grid),
            CellValue::Number(6.0)
        );
    }

    #[test]
    fn translated_vertical_mean_evaluates() {
        let mut grid = Grid::new(
            crate::ColumnCount::from_host(2),
            crate::RowCount::from_host(4),
        );
        for row in 0..3 {
            grid.set(
                CellAddr::from_host(0, row),
                CellValue::Number((row + 1) as f64),
            );
        }
        let translated = translate_formula("vmean(@1$1..@3$1)", 3);
        assert_eq!(translated, "AVG(A1:A3)");
        let expression =
            super::super::formula::parse(&translated).expect("translated formula parses");
        assert_eq!(
            super::super::formula::evaluate(&expression, &grid),
            CellValue::Number(2.0)
        );
    }

    #[test]
    fn translated_column_range_evaluates() {
        let mut grid = Grid::new(
            crate::ColumnCount::from_host(2),
            crate::RowCount::from_host(4),
        );
        grid.set(CellAddr::from_host(0, 0), CellValue::Number(1.0));
        grid.set(CellAddr::from_host(1, 0), CellValue::Number(2.0));
        let translated = translate_formula("vsum($1..$2)", 0);
        assert_eq!(translated, "SUM(A1:B1)");
        let expression =
            super::super::formula::parse(&translated).expect("translated formula parses");
        assert_eq!(
            super::super::formula::evaluate(&expression, &grid),
            CellValue::Number(3.0)
        );
    }

    #[test]
    fn column_letters_continue_past_two_letters() {
        assert_eq!(translate_formula("$26", 0), "Z1");
        assert_eq!(translate_formula("$27", 0), "AA1");
        assert_eq!(translate_formula("$702", 0), "ZZ1");
        assert_eq!(translate_formula("$703", 0), "AAA1");
    }

    #[test]
    fn invalid_references_are_left_alone() {
        // Columns are 1-based; `$0` names no column and must not become `A`.
        assert_eq!(translate_formula("$0", 0), "$0");
        // A cell reference needs a row; an incomplete one must not lose its column.
        assert_eq!(translate_formula("@$3", 0), "@$3");
    }

    #[test]
    fn translate_function() {
        let result = translate_formula("vsum($1..$3)", 0);
        assert!(result.contains("SUM"));
    }

    #[test]
    fn passthrough_a1_style() {
        assert_eq!(translate_formula("=A1+B1", 0), "=A1+B1");
    }
}
