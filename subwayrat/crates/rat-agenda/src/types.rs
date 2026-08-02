//! Core validated data types for agenda items and data sources.

/// Canonical validated Gregorian date shared with date-picker adapters.
pub use ratcore::caldate::CalDate as Date;

/// Valid 24-hour clock time shared with renderer adapters.
pub use ratcore::validated_values::ClockTime as Time;
/// Invalid 24-hour clock component.
pub use ratcore::validated_values::ClockTimeError as TimeError;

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
    #[must_use]
    pub const fn start(self) -> Date {
        self.start
    }

    /// Exclusive range end.
    #[must_use]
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
#[derive(Debug, Clone)]
pub struct AgendaItem {
    pub id: String,
    pub title: String,
    pub status: Option<String>,
    pub priority: Option<char>,
    pub tags: Vec<String>,
    pub scheduled: Option<Date>,
    pub deadline: Option<Date>,
    pub time_start: Option<Time>,
    pub time_end: Option<Time>,
    pub source_file: Option<String>,
    pub source_line: Option<usize>,
}

impl AgendaItem {
    /// The primary date for display (scheduled takes precedence).
    #[must_use]
    pub fn display_date(&self) -> Option<Date> {
        self.scheduled.or(self.deadline)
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
                id: "1".into(),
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
                id: "2".into(),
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
}
