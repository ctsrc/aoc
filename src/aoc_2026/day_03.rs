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
/// assert_eq!(solve_part_1(&mut input_generator(INPUT)), 336);
/// ```
pub fn solve_part_1(input_grid: &mut Grid) -> Count {
    //eprintln!("{}x{}", input_grid.width, input_grid.height);
    //eprintln!("{:?}", input_grid.tree_positions);
    let mut count = 0;
    let s = usize::min(input_grid.height, input_grid.width);
    for s in 2..=s {
        let rect = Rect::new(s, s);
        //eprintln!("rect {rect:?}");
        count += input_grid.rect_overlaps(&rect);
    }
    count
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

    /// Sweep rect over grid and count number of places where all four corners hit a "tree".
    fn rect_overlaps(&self, rect: &Rect) -> Count {
        let mut count = 0;
        for offs_x in 0..=(self.width - rect.width) {
            for offs_y in 0..=(self.width - rect.width) {
                //eprintln!("offset: {offs_x}, {offs_y}");
                let x0 = 1 + offs_x;
                let x1 = offs_x + rect.width;
                let y0 = 1 + offs_y;
                let y1 = offs_y + rect.height;
                if self.tree_positions.contains(&(x0, y0))
                    && self.tree_positions.contains(&(x1, y0))
                    && self.tree_positions.contains(&(x0, y1))
                    && self.tree_positions.contains(&(x1, y1))
                {
                    count += 1;
                }
            }
        }
        count
    }

    /// Sweep and rotate rect over grid and count number of places where all four corners hit a "tree".
    fn rect_overlaps_rotating(&self, rect: &Rect) -> Count {
        //eprintln!("rect: {}x{}", rect.width, rect.height);
        let mut count = 0;
        for offs_x in 0..=(self.width - rect.width) {
            for offs_y in 0..=(self.width - rect.width) {
                for rotational_shift in 0..(rect.width - 1) {
                    //eprintln!("offset: {offs_x}, {offs_y}, rotational shift: {rotational_shift}");
                    let x0 = 1 + offs_x + rotational_shift;
                    let y0 = 1 + offs_y;

                    let x1 = offs_x + rect.width;
                    let y1 = 1 + offs_y + rotational_shift;

                    let x2 = offs_x + rect.width - rotational_shift;
                    let y2 = offs_y + rect.height;

                    let x3 = 1 + offs_x;
                    let y3 = offs_y + rect.height - rotational_shift;
                    if self.tree_positions.contains(&(x0, y0))
                        && self.tree_positions.contains(&(x1, y1))
                        && self.tree_positions.contains(&(x2, y2))
                        && self.tree_positions.contains(&(x3, y3))
                    {
                        count += 1;
                    }
                }
            }
        }
        count
    }
}

#[derive(Debug)]
pub struct Rect {
    width: Width,
    height: Height,
}

impl Rect {
    fn new(width: Width, height: Height) -> Self {
        Self { width, height }
    }
}

/// Convert input string to typed data.
pub fn input_generator(input: &'static str) -> Grid {
    Grid::new(input)
}

/// ### Part Two
///
/// As you're finishing your analysis, one of the Elves points out that
/// the local afforestation protocols don't actually require that the trees
/// be planted in a grid-aligned way. The resulting squares might be *rotated*!
///
/// Your job is once again to count squares, but now, you'll need to include
/// squares at any rotation. For example, these maps each contain one square:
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
/// .#...
/// ....#
/// .....
/// #....
/// ...#.
/// ```
///
/// ```text
/// ..#..
/// .....
/// #...#
/// .....
/// ..#..
/// ```
///
/// ```text
/// ....#..
/// .......
/// #......
/// .......
/// ......#
/// .......
/// ..#....
/// ```
///
/// These maps each contain `6` squares (four small squares, a medium square, and a large square):
///
/// ```text
/// #..#..#
/// .......
/// .......
/// #..#..#
/// .......
/// .......
/// #..#..#
/// ```
///
/// ```text
/// ..#....
/// ....#..
/// .#....#
/// ...#...
/// #....#.
/// ..#....
/// ....#..
/// ```
///
/// This map contains `5` squares:
///
/// ```text
/// #.###
/// .##.#
/// ##.##
/// .#.#.
/// .##.#
/// ```
///
/// This map contains `196` squares:
///
/// ```text
/// #######
/// #######
/// #######
/// #######
/// #######
/// #######
/// #######
/// ```
///
/// Analyze your map again. Allowing for rotated squares, *how many squares does the map contain?*
///
/// ### Example inputs, and their corresponding expected outputs, as doctests
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_2};
/// let example_input = "#...#\n.....\n.....\n.....\n#...#";
/// assert_eq!(solve_part_2(&mut input_generator(example_input)), 1);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_2};
/// let example_input = ".#...\n....#\n.....\n#....\n...#.";
/// assert_eq!(solve_part_2(&mut input_generator(example_input)), 1);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_2};
/// let example_input = "..#..\n.....\n#...#\n.....\n..#..";
/// assert_eq!(solve_part_2(&mut input_generator(example_input)), 1);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_2};
/// let example_input = "....#..\n.......\n#......\n.......\n......#\n.......\n..#....";
/// assert_eq!(solve_part_2(&mut input_generator(example_input)), 1);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_2};
/// let example_input = "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#";
/// assert_eq!(solve_part_2(&mut input_generator(example_input)), 6);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_2};
/// let example_input = "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..";
/// assert_eq!(solve_part_2(&mut input_generator(example_input)), 6);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_2};
/// let example_input = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
/// assert_eq!(solve_part_2(&mut input_generator(example_input)), 5);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{input_generator, solve_part_2};
/// let example_input = "#######\n#######\n#######\n#######\n#######\n#######\n#######";
/// assert_eq!(solve_part_2(&mut input_generator(example_input)), 196);
/// ```
///
/// ### Solution for given input file
///
/// (Input varies for different AoC users. This one is for the input file for my user.)
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_03::{INPUT, input_generator, solve_part_2};
/// //assert_eq!(solve_part_2(&mut input_generator(INPUT)), unimplemented!());
/// ```
pub fn solve_part_2(input_grid: &mut Grid) -> Count {
    let mut count = 0;
    let s = usize::min(input_grid.height, input_grid.width);
    for s in 2..=s {
        let rect = Rect::new(s, s);
        count += input_grid.rect_overlaps_rotating(&rect);
    }

    count
}
