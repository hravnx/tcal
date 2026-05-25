use chrono::{Datelike, Local, NaiveDate};
use std::{env, io::IsTerminal, process};

const WEEKDAYS: &str = "Mo Tu We Th Fr Sa Su";

fn main() {
    let (year, month) = match parse_args(env::args().skip(1).collect()) {
        Ok(date) => date,
        Err(message) => {
            eprintln!("{message}");
            eprintln!("Usage: tcal [YYYY-MM]");
            process::exit(1);
        }
    };

    print_calendar(year, month);
}

fn parse_args(args: Vec<String>) -> Result<(i32, u32), String> {
    match args.as_slice() {
        [] => {
            let today = Local::now().date_naive();
            Ok((today.year(), today.month()))
        }
        [year_month] => parse_year_month(year_month),
        _ => Err("too many arguments".to_string()),
    }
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

    println!("{:^20}", title);
    println!("{WEEKDAYS}");

    let leading_spaces = first_day.weekday().num_days_from_monday();
    for _ in 0..leading_spaces {
        print!("   ");
    }

    for day in 1..=days_in_month(year, month) {
        let weekday = (leading_spaces + day - 1) % 7;
        print_day(day, weekday, color);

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

fn print_day(day: u32, weekday: u32, color: bool) {
    let day_text = format!("{day:>2}");
    let is_weekend = weekday >= 5;

    if color && is_weekend {
        print!("\x1b[38;5;208m{day_text}\x1b[0m");
    } else {
        print!("{day_text}");
    }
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
}
