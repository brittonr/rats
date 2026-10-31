//! Core validated data types for agenda items and data sources.

/// Canonical validated Gregorian date shared with date-picker adapters.
pub use ratcore::caldate::CalDate as Date;

pub use ratcore::priority::InvalidPriority as InvalidPriorityCookie;
/// Shared validated priority cookie.
pub use ratcore::priority::Priority;
/// Valid 24-hour clock time shared with renderer adapters.
pub use ratcore::validated_values::ClockTime as Time;
/// Invalid 24-hour clock component.
pub use ratcore::validated_values::ClockTimeError as TimeError;

/// Validated identity of one agenda item.
///
/// An item identity is a distinct role from a source line or a raw string;
/// empty ids fail validation at the ingestion boundary.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AgendaItemId(String);

/// Error returned when an agenda item id is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmptyAgendaItemId;

impl AgendaItemId {
    /// Validates a non-empty agenda item identity.
    pub fn new(id: String) -> Result<Self, EmptyAgendaItemId> {
        if id.is_empty() {
            Err(EmptyAgendaItemId)
        } else {
            Ok(Self(id))
        }
    }

    /// Returns the backing identity string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Validated source line number (1-based, nonzero).
///
/// A source line is a distinct role from a buffer edit line or a raw
/// integer; zero source lines fail validation at ingestion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceLine(usize);

/// Error returned when a source line is zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroSourceLine;

impl SourceLine {
    /// Validates a nonzero (1-based) source line number.
    pub fn new(line: usize) -> Result<Self, ZeroSourceLine> {
        if line == 0 {
            Err(ZeroSourceLine)
        } else {
            Ok(Self(line))
        }
    }

    /// Returns the 1-based backing line number.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0
    }
}

impl TryFrom<usize> for SourceLine {
    type Error = ZeroSourceLine;

    fn try_from(line: usize) -> Result<Self, Self::Error> {
        Self::new(line)
    }
}

/// An agenda date range with inclusive start and exclusive end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateRange {
    start: Date,
    end: Date,
}

impl DateRange {
    /// Validates an ordered, non-empty date range.
    pub fn new(start: Date, end: Date) -> Result<Self, DateRangeError> {
        if start >= end {
            return Err(DateRangeError::NotIncreasing);
        }
        Ok(Self { start, end })
    }

    /// Inclusive range start.
    pub const fn start(self) -> Date {
        self.start
    }

    /// Exclusive range end.
    pub const fn end(self) -> Date {
        self.end
    }

    /// Returns whether the date is in `[start, end)`.
    #[must_use]
    pub fn contains(self, date: &Date) -> bool {
        *date >= self.start && *date < self.end
    }
}

/// Invalid agenda range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateRangeError {
    /// End was not strictly after start.
    NotIncreasing,
}

impl std::fmt::Display for DateRangeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("agenda range end must be after its start")
    }
}

impl std::error::Error for DateRangeError {}

/// A single agenda item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaItem {
    pub id: AgendaItemId,
    pub title: String,
    pub status: Option<String>,
    pub priority: Option<Priority>,
    pub tags: Vec<String>,
    pub scheduled: Option<Date>,
    pub deadline: Option<Date>,
    pub time_start: Option<Time>,
    pub time_end: Option<Time>,
    pub source_file: Option<String>,
    pub source_line: Option<SourceLine>,
}

impl AgendaItem {
    /// The primary date for display (scheduled takes precedence).
    #[must_use]
    pub fn display_date(&self) -> Option<Date> {
        self.scheduled.or(self.deadline)
    }

    /// The date the item shows on within `range`: its scheduled date when that falls in the
    /// range, otherwise its deadline when that does. The data-source contract and load
    /// validation accept an item for either date, so [`Self::display_date`] alone (scheduled
    /// first, in range or not) hid an item scheduled earlier but due in range.
    #[must_use]
    pub fn display_date_in(&self, range: DateRange) -> Option<Date> {
        self.scheduled
            .filter(|date| range.contains(date))
            .or_else(|| self.deadline.filter(|date| range.contains(date)))
    }
}

/// Trait for providing agenda data. Object-safe.
pub trait AgendaDataSource {
    /// Return items whose scheduled or deadline falls within `range`.
    fn items(&self, range: DateRange) -> Vec<AgendaItem>;
}

/// Blanket implementation for an in-memory agenda item list.
impl AgendaDataSource for Vec<AgendaItem> {
    fn items(&self, range: DateRange) -> Vec<AgendaItem> {
        self.iter()
            .filter(|item| {
                item.scheduled.is_some_and(|date| range.contains(&date))
                    || item.deadline.is_some_and(|date| range.contains(&date))
            })
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> Date {
        Date::new(year, month, day).unwrap()
    }

    fn time(hour: u8, minute: u8) -> Time {
        Time::new(hour, minute).unwrap()
    }

    #[test]
    fn date_weekday_and_arithmetic_use_valid_shared_dates() {
        assert_eq!(date(2026, 3, 26).weekday(), 3);
        assert_eq!(date(2026, 3, 23).weekday(), 0);
        assert_eq!(date(2026, 1, 31).next_day(), date(2026, 2, 1));
        assert_eq!(date(2026, 2, 1).prev_day(), date(2026, 1, 31));
        assert_eq!(date(2024, 2, 1).days_in_month(), 29);
        assert_eq!(date(2025, 2, 1).days_in_month(), 28);
        assert_eq!(date(2026, 3, 26).week_start(), date(2026, 3, 23));
    }

    #[test]
    fn invalid_dates_and_times_fail_instead_of_clamping() {
        assert!(Date::new(2026, 2, 29).is_err());
        assert_eq!(Time::new(24, 0), Err(TimeError::InvalidHour));
        assert_eq!(Time::new(23, 60), Err(TimeError::InvalidMinute));
        assert_eq!(time(9, 5).to_string(), "09:05");
    }

    #[test]
    fn date_range_is_ordered_and_end_exclusive() {
        let range = DateRange::new(date(2026, 3, 1), date(2026, 4, 1)).unwrap();
        assert!(range.contains(&date(2026, 3, 15)));
        assert!(!range.contains(&date(2026, 4, 1)));
        assert_eq!(
            DateRange::new(date(2026, 4, 1), date(2026, 3, 1)),
            Err(DateRangeError::NotIncreasing)
        );
    }

    #[test]
    fn vector_data_source_filters_valid_ranges() {
        let items = vec![
            AgendaItem {
                id: AgendaItemId::new("1".into()).unwrap(),
                title: "A".into(),
                status: None,
                priority: None,
                tags: vec![],
                scheduled: Some(date(2026, 3, 15)),
                deadline: None,
                time_start: None,
                time_end: None,
                source_file: None,
                source_line: None,
            },
            AgendaItem {
                id: AgendaItemId::new("2".into()).unwrap(),
                title: "B".into(),
                status: None,
                priority: None,
                tags: vec![],
                scheduled: Some(date(2026, 4, 15)),
                deadline: None,
                time_start: None,
                time_end: None,
                source_file: None,
                source_line: None,
            },
        ];
        let range = DateRange::new(date(2026, 3, 1), date(2026, 4, 1)).unwrap();
        let result = items.items(range);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].title, "A");
    }

    #[test]
    fn agenda_identity_and_source_line_validate_at_ingestion() {
        // Empty ids, zero source lines, and unsupported cookies fail.
        assert_eq!(AgendaItemId::new(String::new()), Err(EmptyAgendaItemId));
        assert_eq!(SourceLine::new(0), Err(ZeroSourceLine));
        assert!(SourceLine::new(1).is_ok());
        assert_eq!(Priority::new('x').unwrap_err().cookie(), 'x');
        assert!(Priority::new('A').is_ok());
    }
}
