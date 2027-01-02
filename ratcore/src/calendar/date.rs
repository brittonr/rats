//! Validated Gregorian calendar dates and deterministic calendar arithmetic.
//!
//! Dates are canonical operational values: impossible components cannot be
//! constructed, parsed, compared, or rendered as accepted dates.

use core::str::FromStr;

const DAYS_PER_WEEK: i32 = 7;
const WEEKDAY_MONDAY_OFFSET: i32 = 6;
const LEAP_YEAR_DIVISOR: i32 = 4;
const CENTURY_DIVISOR: i32 = 100;
const GREGORIAN_DIVISOR: i32 = 400;
const FIRST_YEAR: i32 = 1;
const LAST_YEAR: i32 = 9_999;
const FIRST_MONTH: u32 = 1;
const SECOND_MONTH: u32 = 2;
const LAST_MONTH_INDEX: usize = 12;
const DAYS_IN_LONG_MONTH: u32 = 31;
const DAYS_IN_SHORT_MONTH: u32 = 30;
const DAYS_IN_FEBRUARY_COMMON: u32 = 28;
const DAYS_IN_FEBRUARY_LEAP: u32 = 29;
const DAYS_IN_COMMON_YEAR: i32 = 365;
const DAYS_BEFORE_MONTH: [i32; LAST_MONTH_INDEX] =
    [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
const LAST_DATE_ORDINAL: i32 = days_before_year(LAST_YEAR + 1) - 1;
const MONTH_OFFSETS: [i32; LAST_MONTH_INDEX] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
const MONTH_NAMES: [&str; LAST_MONTH_INDEX] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const MONTH_NAMES_SHORT: [&str; LAST_MONTH_INDEX] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Stable calendar date rejection reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CalendarDateError {
    /// Text was not canonical `YYYY-MM-DD`.
    InvalidFormat,
    /// Year was outside the canonical four-digit Gregorian range.
    InvalidYear,
    /// Month was outside `1..=12`.
    InvalidMonth,
    /// Day was zero or exceeded the selected month's length.
    InvalidDay,
}

impl std::fmt::Display for CalendarDateError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidFormat => "date must use canonical YYYY-MM-DD form",
            Self::InvalidYear => "date year must be in 1..=9999",
            Self::InvalidMonth => "date month must be in 1..=12",
            Self::InvalidDay => "date day is invalid for its month and year",
        })
    }
}

impl std::error::Error for CalendarDateError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u32)]
enum CalendarMonth {
    January = 1,
    February = 2,
    March = 3,
    April = 4,
    May = 5,
    June = 6,
    July = 7,
    August = 8,
    September = 9,
    October = 10,
    November = 11,
    December = 12,
}

impl CalendarMonth {
    const ALL: [Self; LAST_MONTH_INDEX] = [
        Self::January,
        Self::February,
        Self::March,
        Self::April,
        Self::May,
        Self::June,
        Self::July,
        Self::August,
        Self::September,
        Self::October,
        Self::November,
        Self::December,
    ];

    const fn from_u32(month: u32) -> Option<Self> {
        match month {
            1 => Some(Self::January),
            2 => Some(Self::February),
            3 => Some(Self::March),
            4 => Some(Self::April),
            5 => Some(Self::May),
            6 => Some(Self::June),
            7 => Some(Self::July),
            8 => Some(Self::August),
            9 => Some(Self::September),
            10 => Some(Self::October),
            11 => Some(Self::November),
            12 => Some(Self::December),
            _ => None,
        }
    }

    const fn as_u32(self) -> u32 {
        self as u32
    }

    const fn index(self) -> usize {
        match self {
            Self::January => 0,
            Self::February => 1,
            Self::March => 2,
            Self::April => 3,
            Self::May => 4,
            Self::June => 5,
            Self::July => 6,
            Self::August => 7,
            Self::September => 8,
            Self::October => 9,
            Self::November => 10,
            Self::December => 11,
        }
    }

    const fn days_in_year(self, year: i32) -> u32 {
        match self {
            Self::January
            | Self::March
            | Self::May
            | Self::July
            | Self::August
            | Self::October
            | Self::December => DAYS_IN_LONG_MONTH,
            Self::February if is_leap_year(year) => DAYS_IN_FEBRUARY_LEAP,
            Self::February => DAYS_IN_FEBRUARY_COMMON,
            Self::April | Self::June | Self::September | Self::November => DAYS_IN_SHORT_MONTH,
        }
    }

    const fn next(self) -> Option<Self> {
        match self {
            Self::January => Some(Self::February),
            Self::February => Some(Self::March),
            Self::March => Some(Self::April),
            Self::April => Some(Self::May),
            Self::May => Some(Self::June),
            Self::June => Some(Self::July),
            Self::July => Some(Self::August),
            Self::August => Some(Self::September),
            Self::September => Some(Self::October),
            Self::October => Some(Self::November),
            Self::November => Some(Self::December),
            Self::December => None,
        }
    }

    const fn prev(self) -> Option<Self> {
        match self {
            Self::January => None,
            Self::February => Some(Self::January),
            Self::March => Some(Self::February),
            Self::April => Some(Self::March),
            Self::May => Some(Self::April),
            Self::June => Some(Self::May),
            Self::July => Some(Self::June),
            Self::August => Some(Self::July),
            Self::September => Some(Self::August),
            Self::October => Some(Self::September),
            Self::November => Some(Self::October),
            Self::December => Some(Self::November),
        }
    }
}

const fn is_leap_year(year: i32) -> bool {
    year % LEAP_YEAR_DIVISOR == 0 && (year % CENTURY_DIVISOR != 0 || year % GREGORIAN_DIVISOR == 0)
}

const fn days_before_year(year: i32) -> i32 {
    let previous_year = year - 1;
    previous_year * DAYS_IN_COMMON_YEAR + previous_year / LEAP_YEAR_DIVISOR
        - previous_year / CENTURY_DIVISOR
        + previous_year / GREGORIAN_DIVISOR
}

/// Valid Gregorian date with no timezone or time-of-day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[must_use]
pub struct CalDate {
    year: i32,
    month: CalendarMonth,
    day: u32,
}

impl CalDate {
    fn ordinal(self) -> i32 {
        let day_offset = i32::try_from(self.day.saturating_sub(1)).unwrap_or(0);
        days_before_year(self.year)
            .saturating_add(DAYS_BEFORE_MONTH[self.month.index()])
            .saturating_add(day_offset)
            .saturating_add(i32::from(
                self.month.as_u32() > SECOND_MONTH && is_leap_year(self.year),
            ))
    }

    fn from_ordinal(ordinal: i32) -> Self {
        let clamped_ordinal = ordinal.clamp(0, LAST_DATE_ORDINAL);
        let mut lower_year = FIRST_YEAR;
        let mut upper_year = LAST_YEAR.saturating_add(1);
        while lower_year.saturating_add(1) < upper_year {
            let middle_year = i32::midpoint(lower_year, upper_year);
            if days_before_year(middle_year) <= clamped_ordinal {
                lower_year = middle_year;
            } else {
                upper_year = middle_year;
            }
        }

        let mut remaining = clamped_ordinal.saturating_sub(days_before_year(lower_year));
        for &month in &CalendarMonth::ALL[..LAST_MONTH_INDEX - 1] {
            let length = i32::try_from(month.days_in_year(lower_year)).unwrap_or(0);
            if remaining < length {
                let day = u32::try_from(remaining.max(0))
                    .unwrap_or(0)
                    .saturating_add(1);
                return Self {
                    year: lower_year,
                    month,
                    day,
                };
            }
            remaining = remaining.saturating_sub(length);
        }
        let december_day = u32::try_from(remaining.max(0))
            .unwrap_or(0)
            .saturating_add(1)
            .min(DAYS_IN_LONG_MONTH);
        Self {
            year: lower_year,
            month: CalendarMonth::December,
            day: december_day,
        }
    }

    /// Validates Gregorian date components.
    pub fn new(year: i32, month: u32, day: u32) -> Result<Self, CalendarDateError> {
        if !(FIRST_YEAR..=LAST_YEAR).contains(&year) {
            return Err(CalendarDateError::InvalidYear);
        }
        let Some(valid_month) = CalendarMonth::from_u32(month) else {
            return Err(CalendarDateError::InvalidMonth);
        };
        let month_days = valid_month.days_in_year(year);
        if day == 0 || day > month_days {
            return Err(CalendarDateError::InvalidDay);
        }
        Ok(Self {
            year,
            month: valid_month,
            day,
        })
    }

    /// Parses canonical `YYYY-MM-DD` text.
    pub fn parse(value: &str) -> Result<Self, CalendarDateError> {
        value.parse()
    }

    /// Calendar year.
    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Calendar month in `1..=12`.
    #[must_use]
    pub const fn month(self) -> u32 {
        self.month.as_u32()
    }

    /// Day within the selected month.
    #[must_use]
    pub const fn day(self) -> u32 {
        self.day
    }

    /// Returns the day of week using `0 = Monday` through `6 = Sunday`.
    #[must_use]
    pub fn weekday(self) -> u32 {
        let day = i32::try_from(self.day).unwrap_or(1);
        let mut adjusted_year = self.year;
        if self.month.as_u32() < 3 {
            adjusted_year = adjusted_year.saturating_sub(1);
        }
        let weekday = (adjusted_year + adjusted_year / LEAP_YEAR_DIVISOR
            - adjusted_year / CENTURY_DIVISOR
            + adjusted_year / GREGORIAN_DIVISOR
            + MONTH_OFFSETS[self.month.index()]
            + day)
            % DAYS_PER_WEEK;
        u32::try_from((weekday + WEEKDAY_MONDAY_OFFSET) % DAYS_PER_WEEK).unwrap_or(0)
    }

    /// Returns the number of days in the current month.
    #[must_use]
    pub fn days_in_month(self) -> u32 {
        self.month.days_in_year(self.year)
    }

    /// Returns the next calendar day, saturating at `9999-12-31`.
    pub fn next_day(self) -> Self {
        if self.day < self.days_in_month() {
            return Self {
                day: self.day.saturating_add(1),
                ..self
            };
        }
        if let Some(next_month) = self.month.next() {
            return Self {
                month: next_month,
                day: FIRST_MONTH,
                ..self
            };
        }
        if self.year < LAST_YEAR {
            return Self {
                year: self.year.saturating_add(1),
                month: CalendarMonth::January,
                day: FIRST_MONTH,
            };
        }
        self
    }

    /// Returns the previous calendar day, saturating at `0001-01-01`.
    pub fn prev_day(self) -> Self {
        if self.day > FIRST_MONTH {
            return Self {
                day: self.day.saturating_sub(1),
                ..self
            };
        }
        if let Some(prev_month) = self.month.prev() {
            return Self {
                month: prev_month,
                day: prev_month.days_in_year(self.year),
                ..self
            };
        }
        if self.year > FIRST_YEAR {
            return Self {
                year: self.year.saturating_sub(1),
                month: CalendarMonth::December,
                day: DAYS_IN_LONG_MONTH,
            };
        }
        self
    }

    /// Returns the date offset by `n` days, saturating at supported year bounds.
    ///
    /// Work is bounded by the supported calendar range, not by the magnitude
    /// of `n`.
    ///
    /// # Panics
    ///
    /// Only if the internal validated-date or bounded-ordinal invariant is
    /// broken.
    pub fn add_days(self, n: i32) -> Self {
        if n == 0 {
            return self;
        }
        let day = i64::from(self.day).saturating_add(i64::from(n));
        if (1..=i64::from(self.days_in_month())).contains(&day)
            && let Ok(valid_day) = u32::try_from(day)
        {
            return Self {
                day: valid_day,
                ..self
            };
        }

        let ordinal = i64::from(self.ordinal())
            .saturating_add(i64::from(n))
            .clamp(0, i64::from(LAST_DATE_ORDINAL));
        Self::from_ordinal(i32::try_from(ordinal).unwrap_or(LAST_DATE_ORDINAL))
    }

    /// Returns the first day of this date's month.
    pub const fn first_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    /// Returns Monday of the week containing this date.
    pub fn week_start(self) -> Self {
        let offset = i32::try_from(self.weekday()).unwrap_or(0);
        self.add_days(-offset)
    }

    /// Returns the abbreviated weekday name.
    #[must_use]
    pub fn weekday_name(self) -> &'static str {
        const NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        let index = usize::try_from(self.weekday()).unwrap_or(0);
        NAMES.get(index).copied().unwrap_or(NAMES[0])
    }

    /// Returns the same day in the next month, clamped to the month length.
    pub fn next_month(self) -> Self {
        let (year, month) = match self.month.next() {
            Some(next_month) => (self.year, next_month),
            None if self.year < LAST_YEAR => (self.year.saturating_add(1), CalendarMonth::January),
            None => return self,
        };
        Self {
            year,
            month,
            day: self.day.min(month.days_in_year(year)),
        }
    }

    /// Returns the same day in the previous month, clamped to the month length.
    pub fn prev_month(self) -> Self {
        let (year, month) = match self.month.prev() {
            Some(prev_month) => (self.year, prev_month),
            None if self.year > FIRST_YEAR => {
                (self.year.saturating_sub(1), CalendarMonth::December)
            }
            None => return self,
        };
        Self {
            year,
            month,
            day: self.day.min(month.days_in_year(year)),
        }
    }

    /// Returns the full month name, such as `"January"`.
    #[must_use]
    pub fn month_name(self) -> &'static str {
        MONTH_NAMES[self.month.index()]
    }

    /// Returns the abbreviated month name, such as `"Jan"`.
    #[must_use]
    pub fn month_name_short(self) -> &'static str {
        MONTH_NAMES_SHORT[self.month.index()]
    }

    /// Formats the date as canonical `YYYY-MM-DD`.
    #[must_use]
    pub fn format(self) -> String {
        self.to_string()
    }
}

impl FromStr for CalDate {
    type Err = CalendarDateError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.len() != 10 || value.as_bytes()[4] != b'-' || value.as_bytes()[7] != b'-' {
            return Err(CalendarDateError::InvalidFormat);
        }
        let year = value[0..4]
            .parse::<i32>()
            .map_err(|_| CalendarDateError::InvalidFormat)?;
        let month = value[5..7]
            .parse::<u32>()
            .map_err(|_| CalendarDateError::InvalidFormat)?;
        let day = value[8..10]
            .parse::<u32>()
            .map_err(|_| CalendarDateError::InvalidFormat)?;
        let date = Self::new(year, month, day)?;
        if date.to_string() != value {
            return Err(CalendarDateError::InvalidFormat);
        }
        Ok(date)
    }
}

impl std::fmt::Display for CalDate {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{:04}-{:02}-{:02}",
            self.year,
            self.month.as_u32(),
            self.day
        )
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
