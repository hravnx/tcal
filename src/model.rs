use chrono::{Datelike, Duration, NaiveDate, Weekday};

/// A single day in a rendered month, carrying the semantic facts a renderer
/// needs while leaving styling decisions to the renderer.
pub struct Day {
    /// The calendar date this day represents.
    pub date: NaiveDate,
    /// Whether this date is the current day (as supplied to [`Month::build`]).
    pub is_today: bool,
    /// The Danish public-holiday name for this date, if any.
    pub holiday: Option<&'static str>,
}

impl Day {
    /// Returns `true` if the day falls on a Saturday or Sunday.
    pub fn is_weekend(&self) -> bool {
        matches!(self.date.weekday(), Weekday::Sat | Weekday::Sun)
    }
}

/// A month modeled as an ordered list of [`Day`]s, ready to hand to a renderer.
pub struct Month {
    /// The calendar year (e.g. `2026`).
    pub year: i32,
    /// The month of the year, `1..=12`.
    pub month: u32,
    /// Every day of the month, in ascending order.
    pub days: Vec<Day>,
}

impl Month {
    /// Builds the model for the given year and month.
    ///
    /// `today` is injected rather than read from the clock so the model is
    /// deterministic and testable; pass `Some(date)` to flag the current day
    /// (only dates within this month are marked), or `None` for none.
    pub fn build(year: i32, month: u32, today: Option<NaiveDate>) -> Month {
        let holidays = danish_holidays(year);

        let days = (1..=days_in_month(year, month))
            .map(|day| {
                let date = NaiveDate::from_ymd_opt(year, month, day).expect("valid day");
                let holiday = holidays
                    .iter()
                    .find(|(d, _)| *d == date)
                    .map(|(_, name)| *name);
                Day {
                    date,
                    is_today: today == Some(date),
                    holiday,
                }
            })
            .collect();

        Month { year, month, days }
    }

    /// Returns the display title, e.g. `"April 2026"`.
    pub fn title(&self) -> String {
        format!("{} {}", month_name(self.month), self.year)
    }
}

/// Danish public holidays (helligdage) for the given year, with their names.
fn danish_holidays(year: i32) -> Vec<(NaiveDate, &'static str)> {
    let date = |month, day| NaiveDate::from_ymd_opt(year, month, day).expect("valid holiday");
    let easter = easter_sunday(year);
    let from_easter = |offset| easter + Duration::days(offset);

    let mut days = vec![
        (date(1, 1), "Nytårsdag"),
        (from_easter(-3), "Skærtorsdag"),
        (from_easter(-2), "Langfredag"),
        (easter, "Påskedag"),
        (from_easter(1), "2. påskedag"),
        (from_easter(39), "Kristi himmelfartsdag"),
        (from_easter(49), "Pinsedag"),
        (from_easter(50), "2. pinsedag"),
        (date(12, 25), "Juledag"),
        (date(12, 26), "2. juledag"),
    ];

    // Store bededag was abolished as a public holiday from 2024.
    if year <= 2023 {
        days.push((from_easter(26), "Store bededag"));
    }

    days
}

/// Easter Sunday via the anonymous Gregorian computus.
///
/// See [Wikipedia](https://en.wikipedia.org/wiki/Easter#Anonymous_Gregorian_computus).
fn easter_sunday(year: i32) -> NaiveDate {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = ((h + l - 7 * m + 114) % 31) + 1;
    NaiveDate::from_ymd_opt(year, month as u32, day as u32).expect("valid easter date")
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };

    let first_of_next_month =
        NaiveDate::from_ymd_opt(next_year, next_month, 1).expect("valid next year and month");
    first_of_next_month
        .pred_opt()
        .expect("previous day exists")
        .day()
}

fn month_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => unreachable!("month was already validated"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_leap_year_february() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2025, 2), 28);
    }

    #[test]
    fn calculates_easter_sunday() {
        assert_eq!(
            easter_sunday(2026),
            NaiveDate::from_ymd_opt(2026, 4, 5).unwrap()
        );
        assert_eq!(
            easter_sunday(2024),
            NaiveDate::from_ymd_opt(2024, 3, 31).unwrap()
        );
    }

    #[test]
    fn store_bededag_dropped_from_2024() {
        let bededag_2023 = easter_sunday(2023) + Duration::days(26);
        assert!(
            danish_holidays(2023)
                .iter()
                .any(|(d, _)| *d == bededag_2023)
        );

        let bededag_2024 = easter_sunday(2024) + Duration::days(26);
        assert!(
            !danish_holidays(2024)
                .iter()
                .any(|(d, _)| *d == bededag_2024)
        );
    }

    #[test]
    fn build_has_one_day_per_day_of_month() {
        assert_eq!(Month::build(2024, 2, None).days.len(), 29);
        assert_eq!(Month::build(2025, 2, None).days.len(), 28);
    }

    #[test]
    fn marks_today_only_for_matching_date() {
        let today = NaiveDate::from_ymd_opt(2026, 5, 26).unwrap();
        let month = Month::build(2026, 5, Some(today));
        let flagged: Vec<u32> = month
            .days
            .iter()
            .filter(|d| d.is_today)
            .map(|d| d.date.day())
            .collect();
        assert_eq!(flagged, vec![26]);

        let none = Month::build(2026, 5, None);
        assert!(none.days.iter().all(|d| !d.is_today));
    }

    #[test]
    fn populates_holiday_names() {
        let month = Month::build(2026, 4, None);
        let holiday = |day: u32| {
            month
                .days
                .iter()
                .find(|d| d.date.day() == day)
                .and_then(|d| d.holiday)
        };
        assert_eq!(holiday(3), Some("Langfredag"));
        assert_eq!(holiday(5), Some("Påskedag"));
        assert_eq!(holiday(1), None);
    }

    #[test]
    fn derives_weekend() {
        let month = Month::build(2026, 5, None);
        let weekend = |day: u32| {
            month
                .days
                .iter()
                .find(|d| d.date.day() == day)
                .unwrap()
                .is_weekend()
        };
        assert!(weekend(2)); // Saturday
        assert!(weekend(3)); // Sunday
        assert!(!weekend(4)); // Monday
    }
}
