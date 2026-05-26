use chrono::{Datelike, Local, NaiveDate};
use clap::Parser;
use std::{env, io::IsTerminal};

const WEEKDAYS: &str = "Mo Tu We Th Fr Sa Su";

/// Print a monthly calendar.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Month to display, in YYYY-MM format (defaults to the current month)
    #[arg(value_name = "YYYY-MM", value_parser = parse_year_month)]
    year_month: Option<(i32, u32)>,
}

fn main() {
    let cli = Cli::parse();
    let (year, month) = cli.year_month.unwrap_or_else(|| {
        let today = Local::now().date_naive();
        (today.year(), today.month())
    });

    print_calendar(year, month);
}

fn parse_year_month(input: &str) -> Result<(i32, u32), String> {
    let (year, month) = input
        .split_once('-')
        .ok_or_else(|| "expected date in YYYY-MM format".to_string())?;

    let year = year
        .parse::<i32>()
        .map_err(|_| "year must be a number".to_string())?;
    let month = month
        .parse::<u32>()
        .map_err(|_| "month must be a number".to_string())?;

    if !(1..=12).contains(&month) {
        return Err("month must be between 01 and 12".to_string());
    }

    Ok((year, month))
}

fn print_calendar(year: i32, month: u32) {
    let first_day = NaiveDate::from_ymd_opt(year, month, 1).expect("valid year and month");
    let title = format!("{} {}", month_name(month), year);
    let color = supports_color();

    let today = Local::now().date_naive();
    let today = (today.year() == year && today.month() == month).then(|| today.day());

    let holidays = danish_holidays(year);

    println!("{:^20}", title);
    println!("{WEEKDAYS}");

    let leading_spaces = first_day.weekday().num_days_from_monday();
    for _ in 0..leading_spaces {
        print!("   ");
    }

    for day in 1..=days_in_month(year, month) {
        let weekday = (leading_spaces + day - 1) % 7;
        let date = NaiveDate::from_ymd_opt(year, month, day).expect("valid day");
        print_day(day, weekday, color, today == Some(day), holidays.contains(&date));

        if weekday == 6 {
            println!();
        } else {
            print!(" ");
        }
    }

    let last_weekday = (leading_spaces + days_in_month(year, month) - 1) % 7;
    if last_weekday != 6 {
        println!();
    }
}

fn print_day(day: u32, weekday: u32, color: bool, is_today: bool, is_holiday: bool) {
    let day_text = format!("{day:>2}");
    let is_weekend = weekday >= 5;

    if color {
        let mut codes = String::new();
        if is_holiday {
            codes.push_str("38;5;196;");
        } else if is_weekend {
            codes.push_str("38;5;208;");
        }
        if is_today {
            codes.push_str("4;");
        }
        if codes.is_empty() {
            print!("{day_text}");
        } else {
            codes.pop();
            print!("\x1b[{codes}m{day_text}\x1b[0m");
        }
    } else {
        print!("{day_text}");
    }
}

/// Danish public holidays (helligdage) for the given year.
fn danish_holidays(year: i32) -> Vec<NaiveDate> {
    let date = |month, day| NaiveDate::from_ymd_opt(year, month, day).expect("valid holiday");
    let easter = easter_sunday(year);
    let from_easter = |offset| easter + chrono::Duration::days(offset);

    let mut days = vec![
        date(1, 1),           // Nytårsdag
        from_easter(-3),      // Skærtorsdag
        from_easter(-2),      // Langfredag
        easter,               // Påskedag
        from_easter(1),       // 2. påskedag
        from_easter(39),      // Kristi himmelfartsdag
        from_easter(49),      // Pinsedag
        from_easter(50),      // 2. pinsedag
        date(12, 25),         // Juledag
        date(12, 26),         // 2. juledag
    ];

    // Store bededag was abolished as a public holiday from 2024.
    if year <= 2023 {
        days.push(from_easter(26));
    }

    days
}

/// Easter Sunday via the anonymous Gregorian computus.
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

fn supports_color() -> bool {
    std::io::stdout().is_terminal()
        && env::var_os("NO_COLOR").is_none()
        && env::var("TERM").map_or(true, |term| term != "dumb")
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };

    let first_of_next_month = NaiveDate::from_ymd_opt(next_year, next_month, 1)
        .expect("valid next year and month");
    first_of_next_month.pred_opt().expect("previous day exists").day()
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
    fn parses_year_month() {
        assert_eq!(parse_year_month("2026-05"), Ok((2026, 5)));
    }

    #[test]
    fn rejects_bad_month() {
        assert_eq!(
            parse_year_month("2026-13"),
            Err("month must be between 01 and 12".to_string())
        );
    }

    #[test]
    fn calculates_leap_year_february() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2025, 2), 28);
    }

    #[test]
    fn calculates_easter_sunday() {
        assert_eq!(easter_sunday(2026), NaiveDate::from_ymd_opt(2026, 4, 5).unwrap());
        assert_eq!(easter_sunday(2024), NaiveDate::from_ymd_opt(2024, 3, 31).unwrap());
    }

    #[test]
    fn store_bededag_dropped_from_2024() {
        let bededag_2023 = easter_sunday(2023) + chrono::Duration::days(26);
        assert!(danish_holidays(2023).contains(&bededag_2023));

        let bededag_2024 = easter_sunday(2024) + chrono::Duration::days(26);
        assert!(!danish_holidays(2024).contains(&bededag_2024));
    }
}
