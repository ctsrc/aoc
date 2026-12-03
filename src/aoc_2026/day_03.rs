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

//! ### Day 3: Foggy Forest
//!
//! <https://adventofcode.com/2026/day/3>
//!
//! The train comes to a stop in a large, misty forest. The Elves are here
//! for *petrichor*, and they need the highest quality petrichor possible.
//! The best petrichor comes from natural forests, but the Elves are having
//! trouble remembering whether this part of the forest is
//! [natural](https://en.wikipedia.org/wiki/Old-growth_forest) or
//! [artificial](https://en.wikipedia.org/wiki/Tree_plantation).

/// The local [afforestation](https://en.wikipedia.org/wiki/Afforestation)
/// protocols call for trees in artificial forests to be somewhat evenly spaced,
/// causing them to sometimes appear in predictable arrangements.
/// Even if the forest has been left unattended for a while,
/// these predictable arrangements can sometimes still be detected.
///
/// That's where you come in. The Elves hand you a map of all of the trees
/// in the area (your puzzle input).
pub const INPUT: &str = include_str!("../../input/2026/day3.txt");

solution_printer!(
    3,
    print_solution,
    input_generator,
    INPUT,
    solve_part_1,
    solve_part_2
);

/// ### Part One
///
/// The map is a grid where each position either contains a tree (`#`)
/// or just ground (`.`). Your job is to count the number of times
/// that four trees occur exactly at the four corners of a
/// grid-aligned [square](https://en.wikipedia.org/wiki/Square).
///
/// For example, each of these small maps contains one square:
///
/// ```text
/// #...#
/// .....
/// .....
/// .....
/// #...#
/// ```
///
/// ```text
/// .#..#
/// .....
/// .....
/// .#..#
/// .....
/// ```
///
/// ```text
/// .....
/// .....
/// .##..
/// .##..
/// .....
/// ```
///
/// ```text
/// #.###
/// .##.#
/// ##.##
/// .#.#.
/// .##.#
/// ```
///
/// These maps each contain two squares:
///
/// ```text
/// #..#
/// .##.
/// .##.
/// #..#
/// ```
///
/// ```text
/// #...#
/// .....
/// ..#.#
/// .....
/// #.#.#
/// ```
///
/// ```text
/// #...#..
/// .......
/// ..#...#
/// .......
/// #...#..
/// .......
/// ..#...#
/// ```
///
/// ```text
/// .##..
/// .##.#
/// .....
/// #.##.
/// ..##.
/// ```
///
/// This map contains `5` squares (four small and one large):
///
/// ```text
/// #.#.#
/// .....
/// #.#.#
/// .....
/// #.#.#
/// ```
///
/// This map contains `30` squares:
///
/// ```text
/// #####
/// #####
/// #####
/// #####
/// #####
/// ```
///
/// Analyze your map of all the trees in the area. *How many squares does the map contain?*
///
/// ### Example inputs, and their corresponding expected outputs, as doctests
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_1};
/// let example_input = "#...#\n.....\n.....\n.....\n#...#";
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 1);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_1};
/// let example_input = ".#..#\n.....\n.....\n.#..#\n.....";
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 1);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_1};
/// let example_input = ".....\n.....\n.##..\n.##..\n.....";
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 1);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_1};
/// let example_input = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 1);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_1};
/// let example_input = "#..#\n.##.\n.##.\n#..#";
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 2);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_1};
/// let example_input = "#...#\n.....\n..#.#\n.....\n#.#.#";
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 2);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_1};
/// let example_input = "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#";
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 2);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_1};
/// let example_input = ".##..\n.##.#\n.....\n#.##.\n..##.";
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 2);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_1};
/// let example_input = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 5);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_1};
/// let example_input = "#####\n#####\n#####\n#####\n#####";
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 30);
/// ```
///
/// ### Solution for given input file
///
/// (Input varies for different AoC users. This one is for the input file for my user.)
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{INPUT, input_generator, solve_part_1};
/// assert_eq!(solve_part_1(&mut input_generator(INPUT)), unimplemented!());
/// ```
pub fn solve_part_1<T>(_input_ids: &mut T) -> Count
where
    T: Iterator<Item = GridPosition>,
{
    unimplemented!()
}

pub type Count = i64;

pub enum GridPosition {
    Ground,
    Tree,
}

impl GridPosition {
    fn from_char(c: char) -> Self {
        match c {
            '.' => Self::Ground,
            '#' => Self::Tree,
            _ => panic!("Invalid character: {c}"),
        }
    }
}

/// Convert input string to typed data.
pub fn input_generator(input: &'static str) -> impl Iterator<Item = GridPosition> {
    input
        .chars()
        .filter(|&c| c != '\r' && c != '\n')
        .map(GridPosition::from_char)
}

/// ### Part Two
///
/// ### Example inputs, and their corresponding expected outputs, as doctests
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_2};
/// assert_eq!(solve_part_2(&mut input_generator(unimplemented!())), unimplemented!());
/// ```
///
/// ### Solution for given input file
///
/// (Input varies for different AoC users. This one is for the input file for my user.)
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{INPUT, input_generator, solve_part_2};
/// assert_eq!(solve_part_2(&mut input_generator(INPUT)), unimplemented!());
/// ```
pub fn solve_part_2<T>(_input_grid: &mut T) -> Count
where
    T: Iterator<Item = GridPosition>,
{
    unimplemented!()
}
