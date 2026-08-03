//! Typed logical spreadsheet coordinates and ranges.

use std::str::FromStr;

const MAX_A1_COLUMN_LETTERS: usize = 14;

#[path = "coordinate/types.rs"]
mod types;

pub use types::{A1ParseError, ColumnCount, ColumnIndex, CoordinateError, RowCount, RowIndex};

/// A zero-based logical cell address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CellAddr {
    column: ColumnIndex,
    row: RowIndex,
}

impl ColumnIndex {
    pub fn checked_add_count(self, count: ColumnCount) -> Option<Self> {
        self.host().checked_add(count.host()).map(Self::from_host)
    }

    pub fn is_within(self, count: ColumnCount) -> bool {
        self.host() < count.host()
    }
}

impl RowIndex {
    pub fn checked_add_count(self, count: RowCount) -> Option<Self> {
        self.host().checked_add(count.host()).map(Self::from_host)
    }

    pub fn is_within(self, count: RowCount) -> bool {
        self.host() < count.host()
    }
}

impl CellAddr {
    pub const fn new(column: ColumnIndex, row: RowIndex) -> Self {
        Self { column, row }
    }
    pub(crate) const fn from_host(column: usize, row: usize) -> Self {
        Self::new(ColumnIndex::from_host(column), RowIndex::from_host(row))
    }
    pub fn from_zero_based_u64(column: u64, row: u64) -> Result<Self, CoordinateError> {
        Ok(Self::new(
            ColumnIndex::try_from(column)?,
            RowIndex::try_from(row)?,
        ))
    }
    pub const fn column(self) -> ColumnIndex {
        self.column
    }
    pub const fn row(self) -> RowIndex {
        self.row
    }
    pub const fn with_column(self, column: ColumnIndex) -> Self {
        Self {
            column,
            row: self.row,
        }
    }
    pub const fn with_row(self, row: RowIndex) -> Self {
        Self {
            column: self.column,
            row,
        }
    }
}

impl FromStr for CellAddr {
    type Err = A1ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if input.is_empty() {
            return Err(A1ParseError::Empty);
        }
        let bytes = input.as_bytes();
        let mut split = 0;
        while split < bytes.len() && bytes[split].is_ascii_alphabetic() {
            split += 1;
        }
        if split == 0 {
            return Err(A1ParseError::MissingColumn);
        }
        if split == bytes.len() {
            return Err(A1ParseError::MissingRow);
        }
        if !bytes[split..].iter().all(u8::is_ascii_digit) {
            return Err(A1ParseError::InvalidCharacter);
        }

        let mut column: Option<usize> = None;
        for byte in &bytes[..split] {
            let digit = usize::from(
                byte.to_ascii_uppercase()
                    .checked_sub(b'A')
                    .ok_or(A1ParseError::InvalidCharacter)?,
            );
            column = Some(match column {
                None => digit,
                Some(value) => value
                    .checked_add(1)
                    .and_then(|value| value.checked_mul(26))
                    .and_then(|value| value.checked_add(digit))
                    .ok_or(A1ParseError::Overflow)?,
            });
        }
        let row = parse_one_based_decimal(&input[split..])?;
        Ok(Self::from_host(
            column.ok_or(A1ParseError::MissingColumn)?,
            row,
        ))
    }
}

impl std::fmt::Display for CellAddr {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut value = self.column.host();
        let mut reversed = Vec::with_capacity(MAX_A1_COLUMN_LETTERS);
        for _ in 0..MAX_A1_COLUMN_LETTERS {
            let remainder = value % 26;
            let letter = u8::try_from(remainder)
                .ok()
                .and_then(|value| value.checked_add(b'A'))
                .ok_or(std::fmt::Error)?;
            reversed.push(char::from(letter));
            if value < 26 {
                for output in reversed.iter().rev() {
                    write!(formatter, "{output}")?;
                }
                return write!(formatter, "{}", one_based_decimal(self.row.host()));
            }
            value = value
                .checked_div(26)
                .and_then(|value| value.checked_sub(1))
                .ok_or(std::fmt::Error)?;
        }
        Err(std::fmt::Error)
    }
}

fn parse_one_based_decimal(input: &str) -> Result<usize, A1ParseError> {
    let mut digits = input.as_bytes().to_vec();
    let Some(last_nonzero) = digits.iter().rposition(|digit| *digit != b'0') else {
        return Err(A1ParseError::ZeroRow);
    };
    digits[last_nonzero] = digits[last_nonzero]
        .checked_sub(1)
        .ok_or(A1ParseError::ZeroRow)?;
    let suffix = last_nonzero.checked_add(1).ok_or(A1ParseError::Overflow)?;
    for digit in &mut digits[suffix..] {
        *digit = b'9';
    }
    let zero_based = std::str::from_utf8(&digits).map_err(|_| A1ParseError::InvalidCharacter)?;
    zero_based.parse().map_err(|_| A1ParseError::Overflow)
}

fn one_based_decimal(value: usize) -> String {
    let mut digits = value.to_string().into_bytes();
    let mut has_carry = true;
    for digit in digits.iter_mut().rev() {
        if !has_carry {
            break;
        }
        if *digit == b'9' {
            *digit = b'0';
        } else {
            *digit = digit.saturating_add(1);
            has_carry = false;
        }
    }
    if has_carry {
        digits.insert(0, b'1');
    }
    digits.into_iter().map(char::from).collect()
}

/// A normalized inclusive cell range. Grid bounds are checked by operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRange {
    start: CellAddr,
    end: CellAddr,
}

impl CellRange {
    pub fn new(first: CellAddr, second: CellAddr) -> Self {
        Self {
            start: CellAddr::from_host(
                first.column().host().min(second.column().host()),
                first.row().host().min(second.row().host()),
            ),
            end: CellAddr::from_host(
                first.column().host().max(second.column().host()),
                first.row().host().max(second.row().host()),
            ),
        }
    }
    pub fn from_ordered(start: CellAddr, end: CellAddr) -> Option<Self> {
        (start.column() <= end.column() && start.row() <= end.row()).then_some(Self { start, end })
    }
    pub const fn start(self) -> CellAddr {
        self.start
    }
    pub const fn end(self) -> CellAddr {
        self.end
    }
    pub fn contains(self, address: CellAddr) -> bool {
        address.column() >= self.start.column()
            && address.column() <= self.end.column()
            && address.row() >= self.start.row()
            && address.row() <= self.end.row()
    }
}

impl IntoIterator for CellRange {
    type Item = CellAddr;
    type IntoIter = CellRangeIter;
    fn into_iter(self) -> Self::IntoIter {
        CellRangeIter {
            range: self,
            next: Some(self.start),
        }
    }
}

pub struct CellRangeIter {
    range: CellRange,
    next: Option<CellAddr>,
}

impl Iterator for CellRangeIter {
    type Item = CellAddr;
    fn next(&mut self) -> Option<Self::Item> {
        let current = self.next?;
        self.next = if current == self.range.end {
            None
        } else if current.column() < self.range.end.column() {
            current
                .column()
                .host()
                .checked_add(1)
                .map(|column| CellAddr::from_host(column, current.row().host()))
        } else {
            current
                .row()
                .host()
                .checked_add(1)
                .map(|row| CellAddr::from_host(self.range.start.column().host(), row))
        };
        Some(current)
    }
}

#[cfg(test)]
#[path = "coordinate/tests.rs"]
mod test_cases;
