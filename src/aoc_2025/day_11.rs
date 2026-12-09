/*
 * Copyright (c) 2026 Erik Nordstrøm <erik@nordstroem.no>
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

pub const INPUT: &str = include_str!("../../input/2025/day11.txt");

solution_printer!(
    11,
    print_solution,
    input_parser,
    INPUT,
    solve_part_1,
    solve_part_2
);

/// ### Part One
///
/// ### Example inputs, and their corresponding expected outputs, as doctests
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2025::day_11::{input_parser, solve_part_1};
/// //let example_input = "";
/// //assert_eq!(solve_part_1(&mut input_parser(example_input)), unimplemented!());
/// ```
///
/// ### Solution for given input file
///
/// (Input varies for different AoC users. This one is for the input file for my user.)
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2025::day_11::{INPUT, input_parser, solve_part_1};
/// //assert_eq!(solve_part_1(&mut input_parser(INPUT)), unimplemented!());
/// ```
pub fn solve_part_1<T>(_inputs: &mut T) -> u64
where
    T: Iterator<Item = ()>,
{
    unimplemented!()
}

/// Convert input string to typed data.
pub fn input_parser(_input: &'static str) -> impl Iterator<Item = ()> {
    std::iter::empty()
}

/// ### Part Two
///
/// ### Example inputs, and their corresponding expected outputs, as doctests
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2025::day_11::{input_parser, solve_part_2};
/// //let example_input = "";
/// //assert_eq!(solve_part_2(&mut input_parser(example_input)), unimplemented!());
/// ```
///
/// ### Solution for given input file
///
/// (Input varies for different AoC users. This one is for the input file for my user.)
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2025::day_11::{INPUT, input_parser, solve_part_2};
/// //assert_eq!(solve_part_2(&mut input_parser(INPUT)), unimplemented!());
/// ```
pub fn solve_part_2<T>(_inputs: &mut T) -> u64
where
    T: Iterator<Item = ()>,
{
    unimplemented!()
}
