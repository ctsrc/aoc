//! ## Day 1: The Tyranny of the Rocket Equation
//!
//! [https://adventofcode.com/2019/day/1](https://adventofcode.com/2019/day/1)
//!
//! Santa has become stranded at the edge of the Solar System while delivering
//! presents to other planets! To accurately calculate his position in space,
//! safely align his warp drive, and return to Earth in time to save Christmas,
//! he needs you to bring him measurements from fifty stars.
//!
//! Collect stars by solving puzzles. Two puzzles will be made available on each
//! day in the Advent calendar; the second puzzle is unlocked when you complete
//! the first. Each puzzle grants one star. Good luck!
//!
//! The Elves quickly load you into a spacecraft and prepare to launch.
//!
//! At the first Go / No Go poll, every Elf is Go until the Fuel Counter-Upper.
//! They haven't determined the amount of fuel required yet.
//!
//! Fuel required to launch a given module is based on its mass. Specifically,
//! to find the fuel required for a module, take its mass, divide by three,
//! round down, and subtract 2.
//!
//! For example:
//!
//!   * For a mass of 12, divide by 3 and round down to get 4, then subtract 2 to get 2.
//!   * For a mass of 14, dividing by 3 and rounding down still yields 4, so
//!     the fuel required is also 2.
//!   * For a mass of 1969, the fuel required is 654.
//!   * For a mass of 100756, the fuel required is 33583.
//!
//! The Fuel Counter-Upper needs to know the total fuel requirement. To find it,
//! individually calculate the fuel needed for the mass of each module
//! (your puzzle input), then add together all the fuel values.
//!
//! What is the sum of the fuel requirements for all of the modules on your spacecraft?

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

use aoc_runner_derive::{aoc_generator, aoc};

type Mass = u64;
type FuelRequired = u64;

#[aoc_generator(day1)]
pub fn input_generator (input: &str) -> Vec<Mass>
{
  let mut masses = vec![];

  for mass_str in input.lines()
  {
    masses.push(mass_str.parse::<u64>().unwrap());
  }

  masses
}

#[aoc(day1, part1)]
pub fn solve_part_1 (input_masses: &Vec<Mass>) -> FuelRequired
{
  let mut sum_fuel_required = 0;

  for mass in input_masses
  {
    sum_fuel_required += (mass / 3) - 2;
  }

  sum_fuel_required
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test] fn ex_1 () { assert_eq!(solve_part_1(&input_generator(    "12")),     2); }
  #[test] fn ex_2 () { assert_eq!(solve_part_1(&input_generator(    "14")),     2); }
  #[test] fn ex_3 () { assert_eq!(solve_part_1(&input_generator(  "1969")),   654); }
  #[test] fn ex_4 () { assert_eq!(solve_part_1(&input_generator("100756")), 33583); }
}
