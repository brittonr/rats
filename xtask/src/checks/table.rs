//! Checked TSV tables for native evaluation checks.
//!
//! The retired evaluation rails parsed their matrices with `awk` field
//! counts, emptiness rules, and uniqueness rules. This reader keeps the same
//! record model so the checks fail for exactly the same table shapes.

use std::path::Path;

/// One tab-separated table whose first record is the header.
pub(crate) struct Table {
    /// Repository-relative path used in diagnostics.
    pub relative: String,
    /// Every record, header first.
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads and splits one repository-relative TSV file.
    pub(crate) fn read(root: &Path, relative: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(root.join(relative))
            .map_err(|error| format!("cannot read {relative}: {error}"))?;
        let rows = text
            .lines()
            .map(|line| line.split('\t').map(str::to_string).collect::<Vec<_>>())
            .collect();
        Ok(Self {
            relative: relative.to_string(),
            rows,
        })
    }

    /// Data records with their one-based line numbers.
    pub(crate) fn data(&self) -> impl Iterator<Item = (usize, &[String])> {
        self.rows
            .iter()
            .enumerate()
            .skip(1)
            .map(|(index, row)| (index + 1, row.as_slice()))
    }

    /// Requires every record, header included, to have exactly `columns` fields.
    pub(crate) fn require_width(&self, columns: usize) -> Result<(), String> {
        for (index, row) in self.rows.iter().enumerate() {
            if row.len() != columns {
                return Err(format!(
                    "{} line {}: expected {columns} columns, found {}",
                    self.relative,
                    index + 1,
                    row.len()
                ));
            }
        }
        Ok(())
    }

    /// Requires at least `minimum` records, header included.
    pub(crate) fn require_total_lines(&self, minimum: usize) -> Result<(), String> {
        if self.rows.len() < minimum {
            return Err(format!(
                "{}: expected at least {minimum} lines, found {}",
                self.relative,
                self.rows.len()
            ));
        }
        Ok(())
    }

    /// Requires the named data columns to be non-empty in every data record.
    pub(crate) fn require_non_empty(&self, columns: &[usize]) -> Result<(), String> {
        for (line, row) in self.data() {
            for column in columns {
                if row.get(*column).is_none_or(String::is_empty) {
                    return Err(format!(
                        "{} line {}: column {} is empty",
                        self.relative,
                        line,
                        column + 1
                    ));
                }
            }
        }
        Ok(())
    }

    /// Requires one data column to hold unique values.
    pub(crate) fn require_unique(&self, column: usize) -> Result<(), String> {
        let mut seen = std::collections::BTreeSet::new();
        for (line, row) in self.data() {
            let Some(value) = row.get(column) else {
                return Err(format!(
                    "{} line {}: missing column {}",
                    self.relative,
                    line,
                    column + 1
                ));
            };
            if !seen.insert(value) {
                return Err(format!(
                    "{} line {}: duplicate value '{value}' in column {}",
                    self.relative,
                    line,
                    column + 1
                ));
            }
        }
        Ok(())
    }

    /// Finds the single required record whose first column equals `key`.
    pub(crate) fn require_row(&self, key: &str, rule: &str) -> Result<&[String], String> {
        self.data()
            .find(|(_, row)| row.first().is_some_and(|value| value == key))
            .map(|(_, row)| row)
            .ok_or_else(|| format!("{}: missing required row '{key}' ({rule})", self.relative))
    }

    /// Counts data records whose column equals `value`.
    pub(crate) fn count(&self, column: usize, value: &str) -> usize {
        self.data()
            .filter(|(_, row)| row.get(column).is_some_and(|field| field == value))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::Table;

    fn table(rows: &[&[&str]]) -> Table {
        Table {
            relative: "test.tsv".to_string(),
            rows: rows
                .iter()
                .map(|row| row.iter().map(|field| (*field).to_string()).collect())
                .collect(),
        }
    }

    #[test]
    fn width_covers_the_header() {
        let table = table(&[&["a", "b"], &["1"]]);
        assert!(table.require_width(2).is_err());
    }

    #[test]
    fn data_rules_skip_the_header() {
        let table = table(&[&["a", "b"], &["", "2"], &["3", "4"]]);
        assert!(table.require_non_empty(&[1]).is_ok());
        assert!(table.require_non_empty(&[0]).is_err());
    }

    #[test]
    fn uniqueness_applies_to_data_records() {
        let table = table(&[&["a"], &["x"], &["x"]]);
        assert!(table.require_unique(0).is_err());
    }
}
