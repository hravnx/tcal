use crate::model::{Day, Month};
use chrono::Datelike;
use std::io::{self, Write};

const WEEKDAYS: &str = "Mo Tu We Th Fr Sa Su";

/// Renders a [`Month`] into some output format (terminal text, and later
/// HTML/JSON). Implementations write to a generic sink so the same model can
/// drive any target.
pub trait MonthRenderer {
    /// Writes the rendered representation of `month` to `out`.
    fn render(&self, month: &Month, out: &mut dyn Write) -> io::Result<()>;
}

/// Renders a month as a calendar grid for the terminal.
pub struct TerminalRenderer {
    /// Whether to emit ANSI color/style escape codes. When `false`, output is
    /// plain text.
    pub color: bool,
}

impl MonthRenderer for TerminalRenderer {
    fn render(&self, month: &Month, out: &mut dyn Write) -> io::Result<()> {
        writeln!(out, "{:^20}", month.title())?;
        writeln!(out, "{WEEKDAYS}")?;

        let Some(first) = month.days.first() else {
            return Ok(());
        };

        let leading_spaces = first.date.weekday().num_days_from_monday();
        for _ in 0..leading_spaces {
            write!(out, "   ")?;
        }

        for (index, day) in month.days.iter().enumerate() {
            let weekday = (leading_spaces as usize + index) % 7;
            self.write_day(day, out)?;

            if weekday == 6 {
                writeln!(out)?;
            } else {
                write!(out, " ")?;
            }
        }

        let last_weekday = (leading_spaces as usize + month.days.len() - 1) % 7;
        if last_weekday != 6 {
            writeln!(out)?;
        }

        Ok(())
    }
}

impl TerminalRenderer {
    fn write_day(&self, day: &Day, out: &mut dyn Write) -> io::Result<()> {
        let text = format!("{:>2}", day.date.day());

        if !self.color {
            return write!(out, "{text}");
        }

        let mut codes = String::new();
        if day.holiday.is_some() {
            codes.push_str("38;5;196;");
        } else if day.is_weekend() {
            codes.push_str("38;5;208;");
        }
        if day.is_today {
            codes.push_str("4;");
        }

        if codes.is_empty() {
            write!(out, "{text}")
        } else {
            codes.pop();
            write!(out, "\x1b[{codes}m{text}\x1b[0m")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn render(month: &Month, color: bool) -> String {
        let mut buf = Vec::new();
        TerminalRenderer { color }
            .render(month, &mut buf)
            .expect("render");
        String::from_utf8(buf).expect("utf8")
    }

    #[test]
    fn plain_output_has_no_escape_codes() {
        let month = Month::build(2026, 5, None);
        let out = render(&month, false);
        assert!(!out.contains('\x1b'));
        assert!(out.contains("May 2026"));
        assert!(out.contains(WEEKDAYS));
        // May 2026 starts on Friday; first week ends "... 1  2  3\n".
        assert!(out.contains(" 1  2  3\n"));
    }

    #[test]
    fn color_output_styles_today_holiday_and_weekend() {
        let today = NaiveDate::from_ymd_opt(2026, 4, 13).unwrap(); // a Monday, not a holiday
        let month = Month::build(2026, 4, Some(today));
        let out = render(&month, true);
        assert!(out.contains("\x1b[4m13\x1b[0m")); // today underlined
        assert!(out.contains("\x1b[38;5;196m 3\x1b[0m")); // Langfredag, red
        assert!(out.contains("\x1b[38;5;208m 4\x1b[0m")); // Saturday, orange
    }
}
