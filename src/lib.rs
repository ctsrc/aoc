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

//! ## Advent of Code Solutions
//!
//! My solutions for [Advent of Code](https://adventofcode.com/) in Rust.
//!
//! Source on GitHub: <https://github.com/ctsrc/aoc>

macro_rules! solution_printer {
    ($day_n: expr_2021, $printer_name: ident, $input_parser: ident, $input: ident, $solver_part_1: ident, $solver_part_2: ident) => {
        use std::io::Write;
        pub fn $printer_name(part: crate::Part) -> std::io::Result<()> {
            if part == crate::Part::Both {
                $printer_name(crate::Part::One)?;
                return $printer_name(crate::Part::Two);
            }

            let stdout = std::io::stdout();
            writeln!(stdout.lock(), "Day {}, part {}", $day_n, part)?;

            let t0 = std::time::Instant::now();
            let mut input = $input_parser($input);
            let t1 = std::time::Instant::now();
            let solution: String = match part {
                crate::Part::One => format!("{}", $solver_part_1(&mut input)),
                crate::Part::Two => format!("{}", $solver_part_2(&mut input)),
                crate::Part::Both => unreachable!(),
            };
            let t2 = std::time::Instant::now();

            let mut handle = stdout.lock();
            writeln!(handle, "  - Input parser: {:?}", t1 - t0)?;
            writeln!(handle, "  - Solver: {:?}", t2 - t1)?;
            let mut solution_lines = solution.lines();
            let solution_first_line = solution_lines.next().unwrap();
            writeln!(handle, "  - Solution: {}", solution_first_line)?;
            while let Some(solution_line) = solution_lines.next() {
                writeln!(handle, "              {}", solution_line)?;
            }
            Ok(())
        }
    };
}

#[macro_export]
macro_rules! debug_log {
    ($log_entry: expr_2021) => {
        let ts = Utc::now();
        let stdout = std::io::stdout();
        writeln!(stdout.lock(), "{} -- {}", ts, $log_entry)
    };
}

pub mod aoc_2019;
pub mod aoc_2025;
pub mod aoc_2026;

pub type PrintSolution = fn(Part) -> std::io::Result<()>;

/// All implemented solutions for one Advent of Code year.
/// `days[n - 1]` is the printer for day `n`.
pub struct Year {
    pub year: u16,
    pub days: &'static [PrintSolution],
}

impl Year {
    /// Number of implemented days (the highest day number available).
    pub fn day_count(&self) -> usize {
        self.days.len()
    }

    /// Printer for a 1-based day number, if it is implemented.
    pub fn day(&self, day: usize) -> Option<PrintSolution> {
        day.checked_sub(1)
            .and_then(|index| self.days.get(index))
            .copied()
    }
}

pub const YEARS: &[Year] = &[
    Year {
        year: 2019,
        days: &[
            aoc_2019::day_01::print_solution,
            aoc_2019::day_02::print_solution,
            aoc_2019::day_03::print_solution,
            aoc_2019::day_04::print_solution,
            aoc_2019::day_05::print_solution,
            aoc_2019::day_06::print_solution,
            aoc_2019::day_07::print_solution,
            aoc_2019::day_08::print_solution,
            aoc_2019::day_09::print_solution,
        ],
    },
    Year {
        year: 2025,
        days: &[
            aoc_2025::day_01::print_solution,
            aoc_2025::day_02::print_solution,
            aoc_2025::day_03::print_solution,
            aoc_2025::day_04::print_solution,
            aoc_2025::day_05::print_solution,
            aoc_2025::day_06::print_solution,
            aoc_2025::day_07::print_solution,
            aoc_2025::day_08::print_solution,
            aoc_2025::day_09::print_solution,
            aoc_2025::day_10::print_solution,
            aoc_2025::day_11::print_solution,
            aoc_2025::day_12::print_solution,
        ],
    },
    Year {
        year: 2026,
        days: &[
            aoc_2026::day_01::print_solution,
            aoc_2026::day_02::print_solution,
            aoc_2026::day_03::print_solution,
            aoc_2026::day_04::print_solution,
            aoc_2026::day_05::print_solution,
            aoc_2026::day_06::print_solution,
        ],
    },
];

/// Looks up a year's solutions by its number.
pub fn find_year(year: u16) -> Option<&'static Year> {
    YEARS.iter().find(|y| y.year == year)
}

/// The most recent year that has solutions.
pub fn latest_year() -> &'static Year {
    YEARS
        .iter()
        .max_by_key(|y| y.year)
        .expect("at least one year must be registered in YEARS")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    One,
    Two,
    Both,
}

impl std::fmt::Display for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        f.write_fmt(format_args!(
            "{}",
            match self {
                Part::One => "1",
                Part::Two => "2",
                Part::Both => "Both",
            }
        ))
    }
}
