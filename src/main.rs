mod model;
mod render;

use chrono::{Datelike, Local};
use clap::Parser;
use model::Month;
use render::{MonthRenderer, TerminalRenderer};
use std::{env, io::IsTerminal};

/// Print a monthly calendar.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Month to display, in YYYY-MM format (defaults to the current month)
    #[arg(value_name = "YYYY-MM", value_parser = parse_year_month)]
    year_month: Option<(i32, u32)>,
}

fn main() -> std::io::Result<()> {
    let cli = Cli::parse();
    let today = Local::now().date_naive();
    let (year, month) = cli.year_month.unwrap_or((today.year(), today.month()));

    let today = (today.year() == year && today.month() == month).then_some(today);
    let calendar = Month::build(year, month, today);

    let renderer = TerminalRenderer {
        color: supports_color(),
    };
    renderer.render(&calendar, &mut std::io::stdout().lock())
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

fn supports_color() -> bool {
    std::io::stdout().is_terminal()
        && env::var_os("NO_COLOR").is_none()
        && env::var("TERM").map_or(true, |term| term != "dumb")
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
}
