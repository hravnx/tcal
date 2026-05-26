# tcal

A small terminal calendar that prints a single month, with Danish public
holidays highlighted.

## Usage

```sh
tcal            # current month
tcal 2026-04    # a specific month, in YYYY-MM format
```

Example:

```
     April 2026
Mo Tu We Th Fr Sa Su
       1  2  3  4  5
 6  7  8  9 10 11 12
13 14 15 16 17 18 19
20 21 22 23 24 25 26
27 28 29 30
```

When stdout is a terminal, days are colored:

- **Red** — Danish public holidays (helligdage), including the Easter-based
  movable days. Store bededag is only treated as a holiday through 2023, since
  it was abolished from 2024.
- **Orange** — weekends (Saturday/Sunday).
- **Underline** — today (only when the current month is shown).

Color is disabled automatically when output is piped, when `NO_COLOR` is set, or
when `TERM=dumb`.

## Build

```sh
cargo build --release
cargo run -- 2026-04
cargo test
```

## Project layout

The calendar is split into a model and a renderer so output formats can be added
without touching the calendar logic:

- `src/model.rs` — builds a `Month` (a list of `Day`s with today/holiday facts).
  Holiday dates are computed with an Easter computus.
- `src/render.rs` — the `MonthRenderer` trait and `TerminalRenderer`, which
  writes the ANSI-colored grid.
- `src/main.rs` — CLI argument parsing (clap) and wiring.
