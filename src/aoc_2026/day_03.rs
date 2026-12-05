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

use std::collections::HashSet;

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
pub fn solve_part_1(input_grid: &mut Grid) -> Count {
    eprintln!("{input_grid:?}");
    unimplemented!()
}

pub type Width = usize;
pub type Height = usize;
pub type RowIndex = usize;
pub type ColIndex = usize;
pub type TreePosition = (RowIndex, ColIndex);

pub type Count = usize;

#[derive(Debug)]
pub struct Grid {
    width: Width,
    height: Height,
    tree_positions: HashSet<TreePosition>,
}

impl Grid {
    pub fn new(input: &'static str) -> Self {
        let mut max_width_seen = 0;
        let mut cur_row = 1;
        let mut cur_col = 0;
        let mut num_lines_started = 1;
        let mut num_lines_ended = 0;
        let mut tree_positions = HashSet::new();

        for cur_char in input.chars() {
            // at times where number of lines started and number of lines ended are the same,
            // we are processing the first character of the next line after an '\n'.
            // we care about this because we want to be able to handle input files both with
            // and without a final '\n' at the end, and to count the total number of lines
            // as the same regardless.
            if num_lines_started == num_lines_ended {
                num_lines_started += 1;
            }

            cur_col += 1;

            match cur_char {
                '.' => {
                    // Ground
                }
                '#' => {
                    // Tree
                    let tree_position = (cur_row, cur_col);
                    tree_positions.insert(tree_position);
                }
                '\n' => {
                    num_lines_ended += 1;
                    cur_row += 1;
                    cur_col = 0;
                }
                _ => {
                    panic!("Unrecognised character: {}", cur_char);
                }
            }

            if cur_col > max_width_seen {
                max_width_seen = cur_col;
            }
        }

        Self {
            width: max_width_seen,
            height: num_lines_started,
            tree_positions,
        }
    }
}

/// Convert input string to typed data.
pub fn input_generator(input: &'static str) -> Grid {
    Grid::new(input)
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
pub fn solve_part_2(_input_grid: &mut Grid) -> Count {
    unimplemented!()
}
