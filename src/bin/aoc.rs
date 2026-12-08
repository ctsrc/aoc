/*
 * Copyright (c) 2019, 2020, 2026 Erik Nordstrøm <erik@nordstroem.no>
 *
 * Permission to use, copy, modify, and/or distribute this software for any
 * purpose with or without fee is hereby granted, provided that the above
 * copyright notice and this permission notice appear in all copies.
 *
 * THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
 * WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
 * MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
 * ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
 * WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
 * ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
 * OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
 */

use std::io;
use std::str::FromStr;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser};

use codetrotter_aoc_solutions::{Part, PrintSolution, YEARS, Year, find_year, latest_year};

/// Advent of Code solutions
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Year to solve. Defaults to the latest year with solutions.
    #[arg(short, long, value_parser = parse_year)]
    year: Option<u16>,

    /// Run all implemented solutions: every year, or only --year if given.
    #[arg(short, long, conflicts_with = "days")]
    all: bool,

    /// Days to solve, as `day` or `day.part` (e.g. `3` or `1.2`).
    /// Defaults to the last implemented day of the selected year.
    #[arg(value_name = "DAY[.PART]", value_parser = DaySpec::from_str)]
    days: Vec<DaySpec>,
}

/// Accepts only years registered in `YEARS`.
fn parse_year(s: &str) -> Result<u16, String> {
    let year: u16 = s.parse().map_err(|_| format!("invalid year `{s}`"))?;

    if find_year(year).is_some() {
        Ok(year)
    } else {
        let available: Vec<String> = YEARS.iter().map(|y| y.year.to_string()).collect();
        Err(format!(
            "no solutions for year {year} (available: {})",
            available.join(", ")
        ))
    }
}

/// A day with an optional part, e.g. `3` or `1.2`.
#[derive(Clone, Copy, Debug)]
struct DaySpec {
    day: usize,
    part: Part,
}

impl FromStr for DaySpec {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (day_str, part_str) = match s.split_once('.') {
            Some((day, part)) => (day, Some(part)),
            None => (s, None),
        };

        let day = day_str
            .parse::<usize>()
            .map_err(|_| format!("invalid day `{day_str}`"))?;

        let part = match part_str {
            None => Part::Both,
            Some("1") => Part::One,
            Some("2") => Part::Two,
            Some(other) => return Err(format!("invalid part `{other}`, expected 1 or 2")),
        };

        Ok(Self { day, part })
    }
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();
    let mut cmd = Cli::command();

    if cli.all {
        let years: Vec<&Year> = match cli.year {
            Some(year) => vec![find_year(year).unwrap_or_else(|| {
                cmd.error(ErrorKind::InvalidValue, format!("unknown year {year}"))
                    .exit()
            })],
            None => YEARS.iter().collect(),
        };

        for year in years {
            for print_solution in year.days {
                print_solution(Part::Both)?;
            }
        }
        return Ok(());
    }

    let year = match cli.year {
        Some(year) => find_year(year).unwrap_or_else(|| {
            cmd.error(ErrorKind::InvalidValue, format!("unknown year {year}"))
                .exit()
        }),
        None => latest_year(),
    };

    let requests = if cli.days.is_empty() {
        vec![DaySpec {
            day: year.day_count(),
            part: Part::Both,
        }]
    } else {
        cli.days
    };

    // Validate every request before printing anything, so a typo
    // doesn't leave the output half-finished.
    let mut plan: Vec<(PrintSolution, Part)> = Vec::with_capacity(requests.len());
    for spec in requests {
        let print_solution = year.day(spec.day).unwrap_or_else(|| {
            cmd.error(
                ErrorKind::InvalidValue,
                format!(
                    "day {} is not implemented for {} (available: 1..={})",
                    spec.day,
                    year.year,
                    year.day_count()
                ),
            )
            .exit()
        });
        plan.push((print_solution, spec.part));
    }

    for (print_solution, part) in plan {
        print_solution(part)?;
    }

    Ok(())
}
