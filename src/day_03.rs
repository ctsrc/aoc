/*
 * Copyright (c) 2019 Erik Nordstrøm <erik@nordstroem.no>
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

//! ## Day 3: Crossed Wires
//!
//! [https://adventofcode.com/2019/day/3](https://adventofcode.com/2019/day/3)
//!
//! The gravity assist was successful, and you're well on your way to the Venus
//! refuelling station. During the rush back on Earth, the fuel management system
//! wasn't completely installed, so that's next on the priority list.
//!
//! Opening the front panel reveals a jumble of wires. Specifically, *two wires* are
//! connected to a central port and extend outward on a grid. You trace the path
//! each wire takes as it leaves the central port, one wire per line of text
//! (your puzzle input).
//!
//! The wires twist and turn, but the two wires occasionally cross paths.
//! To fix the circuit, you need to *find the intersection point closest to
//! the central port*. Because the wires are on a grid, use the
//! [Manhattan distance](https://en.wikipedia.org/wiki/Taxicab_geometry) for this
//! measurement. While the wires do technically cross right at the central port
//! where they both start, this point does not count, nor does a wire count as
//! crossing with itself.
//!
//! For example, if the first wire's path is `R8,U5,L5,D3`, then starting from
//! the central port (`o`), it goes right `8`, up `5`, left `5`, and finally down `3`:
//!
//! ```text
//! ...........
//! ...........
//! ...........
//! ....+----+.
//! ....|....|.
//! ....|....|.
//! ....|....|.
//! .........|.
//! .o-------+.
//! ...........
//! ```
//!
//! Then, if the second wire's path is `U7,R6,D4,L4`, it goes
//! up `7`, right `6`, down `4`, and left `4`:
//!
//! ```text
//! ...........
//! .+-----+...
//! .|.....|...
//! .|..+--X-+.
//! .|..|..|.|.
//! .|.-X--+.|.
//! .|..|....|.
//! .|.......|.
//! .o-------+.
//! ...........
//! ```
//!
//! These wires cross at two locations (marked `X`), but the lower-left one is
//! closer to the central port: its distance is `3 + 3 = 6`.
//!
//! Here are a few more examples:
//!
//!   * ```text
//!     R75,D30,R83,U83,L12,D49,R71,U7,L72
//!     U62,R66,U55,R34,D71,R55,D58,R83
//!     ```
//!     = distance `159`
//!   * ```text
//!     R98,U47,R26,D63,R33,U87,L62,D20,R33,U53,R51
//!     U98,R91,D20,R16,D67,R40,U7,R15,U6,R7
//!     ```
//!     = distance `135`
//!
//! *What is the Manhattan distance* from the central port to the closest intersection?

use aoc_runner_derive::{aoc_generator, aoc};

pub struct Vec2
{
  x: i16,
  y: i16,
}

#[aoc_generator(day3)]
pub fn input_generator (input: &str) -> (Vec<Vec2>, Vec<Vec2>)
{
  let result = (vec![], vec![]);
  unimplemented!();
  result
}

#[aoc(day3, part1)]
pub fn solve_part_1 (input_wires: &(Vec<Vec2>, Vec<Vec2>)) -> u16
{
  unimplemented!();
}

const P1EX1INPUT: &str =
  "R8,U5,L5,D3\n\
   U7,R6,D4,L4";
#[test] fn part_one_ex_1 () { assert_eq!(solve_part_1(&mut input_generator(P1EX1INPUT)), 6); }

const P1EX2INPUT: &str =
  "R75,D30,R83,U83,L12,D49,R71,U7,L72\n\
   U62,R66,U55,R34,D71,R55,D58,R83";
#[test] fn part_one_ex_2 () { assert_eq!(solve_part_1(&mut input_generator(P1EX2INPUT)), 159); }

const P1EX3INPUT: &str =
  "R98,U47,R26,D63,R33,U87,L62,D20,R33,U53,R51\n\
   U98,R91,D20,R16,D67,R40,U7,R15,U6,R7";
#[test] fn part_one_ex_3 () { assert_eq!(solve_part_1(&mut input_generator(P1EX3INPUT)), 135); }

/*
/// ### Part Two
///
/// [https://adventofcode.com/2019/day/3#part2](https://adventofcode.com/2019/day/3#part2)
///
#[aoc(day3, part2)]
pub fn solve_part_2 (input_wires: &(Vec<Vec2>, Vec<Vec2>)) -> ()
{
  unimplemented!();
}
*/
