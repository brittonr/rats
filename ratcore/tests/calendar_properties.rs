use ratcore::caldate::CalDate;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// Howard Hinnant's civil calendar algorithms, independent of `CalDate`.
fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let month = i64::from(month);
    let day = i64::from(day);
    let mut year = i64::from(year);
    year -= i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

fn civil_from_days(mut days: i64) -> (i32, u32, u32) {
    days += 719_468;
    let era = if days >= 0 { days } else { days - 146_096 } / 146_097;
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    (
        (year + i64::from(month <= 2)) as i32,
        month as u32,
        day as u32,
    )
}

fn weekday_monday_zero(year: i32, month: u32, day: u32) -> u32 {
    (((days_from_civil(year, month, day) + 3) % 7 + 7) % 7) as u32
}

fn days_in_month_reference(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
            if leap { 29 } else { 28 }
        }
    }
}

#[test]
fn civil_date_arithmetic_matches_an_independent_calendar() {
    let mut failures = Vec::new();
    let mut rng = Rng(0x1234_5678_9abc_def1);
    let mut cases = Vec::new();
    for year in [
        1, 4, 100, 400, 1582, 1600, 1700, 1800, 1899, 1900, 1904, 1970, 1999, 2000, 2023, 2024,
        2026, 2099, 2100, 2400, 9998, 9999,
    ] {
        for month in 1..=12 {
            cases.push((year, month, 1));
            cases.push((year, month, days_in_month_reference(year, month)));
            cases.push((year, month, days_in_month_reference(year, month) / 2 + 1));
        }
    }
    for _ in 0..800 {
        let year = 1 + rng.below(9999) as i32;
        let month = 1 + rng.below(12) as u32;
        let day = 1 + rng.below(days_in_month_reference(year, month) as usize) as u32;
        cases.push((year, month, day));
    }

    for (year, month, day) in cases {
        let date = CalDate::new(year, month, day).expect("valid case date");
        if date.weekday() != weekday_monday_zero(year, month, day) {
            failures.push(format!(
                "{date:?}: weekday {} != {}",
                date.weekday(),
                weekday_monday_zero(year, month, day)
            ));
        }
        if date.days_in_month() != days_in_month_reference(year, month) {
            failures.push(format!(
                "{date:?}: days_in_month {} != {}",
                date.days_in_month(),
                days_in_month_reference(year, month)
            ));
        }
        let ordinal = days_from_civil(year, month, day);
        for offset in [-400i64, -31, -1, 0, 1, 31, 400] {
            let target = ordinal + offset;
            let (expected_year, expected_month, expected_day) = civil_from_days(target);
            if !(1..=9999).contains(&expected_year) {
                continue;
            }
            let expected = CalDate::new(expected_year, expected_month, expected_day)
                .expect("civil result is valid");
            let actual = date.add_days(i32::try_from(offset).unwrap());
            if actual != expected {
                failures.push(format!(
                    "{date:?} + {offset} = {actual:?}, expected {expected:?}"
                ));
            }
        }
        let next = date.next_day();
        if next != date.add_days(1) && date != CalDate::new(9999, 12, 31).unwrap() {
            failures.push(format!("{date:?}: next_day {next:?} != add_days(1)"));
        }
        let next_month = date.next_month();
        let (expected_year, expected_month) = if month == 12 {
            (year + 1, 1)
        } else {
            (year, month + 1)
        };
        if year != 9999 {
            let expected_day = day.min(days_in_month_reference(expected_year, expected_month));
            let expected = CalDate::new(expected_year, expected_month, expected_day)
                .expect("valid next month");
            if next_month != expected {
                failures.push(format!(
                    "{date:?}: next_month {next_month:?} != {expected:?}"
                ));
            }
        }
        let previous_month = date.prev_month();
        let (expected_year, expected_month) = if month == 1 {
            (year - 1, 12)
        } else {
            (year, month - 1)
        };
        if year != 1 {
            let expected_day = day.min(days_in_month_reference(expected_year, expected_month));
            let expected = CalDate::new(expected_year, expected_month, expected_day)
                .expect("valid prev month");
            if previous_month != expected {
                failures.push(format!(
                    "{date:?}: prev_month {previous_month:?} != {expected:?}"
                ));
            }
        }
    }
    assert!(failures.is_empty());
}
