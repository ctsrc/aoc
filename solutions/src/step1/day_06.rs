/*
 * Copyright (c) 2020 Erik Nordstrøm <erik@nordstroem.no>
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

use std::collections::HashMap;
use std::collections::hash_map::Entry;

solution_printer!(6, print_solution, input_generator, INPUT, solve_part_1, solve_part_2);

pub const INPUT: &str = include_str!("../../../input/2019/day6.txt");

/// ### Day 6: Universal Orbit Map
///
/// [https://adventofcode.com/2019/day/6](https://adventofcode.com/2019/day/6)
///
/// You've landed at the Universal Orbit Map facility on Mercury.  Because
/// navigation in space often involves transferring between orbits, the orbit
/// maps here are useful for finding efficient routes between, for example, you
/// and Santa. You download a map of the local orbits (your puzzle input).
///
/// Except for the universal Center of Mass (`COM`), every object in space is in
/// orbit around exactly one other object.  An [orbit](https://en.wikipedia.org/wiki/Orbit) looks roughly like this:
///
/// ```text
///                   \
///                    \
///                     |
///                     |
/// AAA--> o            o <--BBB
///                     |
///                     |
///                    /
///                   /
/// ```
///
/// In this diagram, the object `BBB` is in orbit around `AAA`. The path that `BBB`
/// takes around `AAA` (drawn with lines) is only partly shown. In the map data,
/// this orbital relationship is written `AAA)BBB`, which means "`BBB` is in orbit
/// around `AAA`".
///
/// Before you use your map data to plot a course, you need to make sure it
/// wasn't corrupted during the download.  To verify maps, the Universal Orbit
/// Map facility uses *orbit count checksums* - the total number of *direct orbits*
/// (like the one shown above) and *indirect orbits*.
///
/// Whenever `A` orbits `B` and `B` orbits `C`, then `A` *indirectly orbits* `C`.  This chain
/// can be any number of objects long: if `A` orbits `B`, `B` orbits `C`, and `C` orbits
/// `D`, then `A` indirectly orbits `D`.
///
/// For example, suppose you have the following map:
///
/// ```text
/// COM)B
/// B)C
/// C)D
/// D)E
/// E)F
/// B)G
/// G)H
/// D)I
/// E)J
/// J)K
/// K)L
/// ```
///
/// Visually, the above map of orbits looks like this:
///
/// ```text
///         G - H       J - K - L
///        /           /
/// COM - B - C - D - E - F
///                \
///                 I
/// ```
///
/// In this visual representation, when two objects are connected by a line,
/// the one on the right directly orbits the one on the left.
///
/// Here, we can count the total number of orbits as follows:
///
///   - `D` directly orbits `C` and indirectly orbits `B` and `COM`, a total of `3`
///     orbits.
///   - `L` directly orbits `K` and indirectly orbits `J`, `E`, `D`, `C`, `B`, and `COM`, a
///     total of `7` orbits.
///   - `COM` orbits nothing.
///
/// The total number of direct and indirect orbits in this example is `42`.
///
/// *What is the total number of direct and indirect orbits* in your map data?
///
/// ### Examples
///
/// ```
/// use aoc_2019::day_06::{Orbits, input_generator, solve_part_1};
///
/// const EXINPUT: &str =
///   "COM)B\n\
///    B)C\n\
///    C)D\n\
///    D)E\n\
///    E)F\n\
///    B)G\n\
///    G)H\n\
///    D)I\n\
///    E)J\n\
///    J)K\n\
///    K)L";
///
/// assert_eq!(solve_part_1(&input_generator(EXINPUT)), 42);
/// ```
///
/// ### Solution
///
/// ⚠️ SPOILER ALERT ⚠️
///
/// ```
/// use aoc_2019::day_06::{INPUT, input_generator, solve_part_1};
/// assert_eq!(solve_part_1(&input_generator(INPUT)), 333679);
/// ```
pub fn solve_part_1 (input_orbits: &Orbits) -> u32
{
  get_total_orbits_direct_and_indirect(input_orbits, "COM", 0)
}

fn get_total_orbits_direct_and_indirect (input_orbits: &Orbits, planet: &str, num_others_orbited_by_planet: u32) -> u32
{
  match input_orbits.get(planet)
  {
    None => num_others_orbited_by_planet,
    Some(orbiters) =>
    {
      num_others_orbited_by_planet + orbiters.iter().map(|&orbiter|
        get_total_orbits_direct_and_indirect(input_orbits, orbiter, num_others_orbited_by_planet + 1)).sum::<u32>()
    },
  }
}

pub type Orbits<'a> = HashMap<&'a str, Vec<&'a str>>;

pub fn input_generator (input: &str) -> Orbits
{
  let mut orbits = Orbits::new();

  for orbit in input.lines()
  {
    let (orbited, remain) = orbit.split_at(orbit.find(")").unwrap());
    let orbiter = &remain[1..];
    let orbiters = orbits.entry(orbited).or_insert(Default::default());
    orbiters.push(orbiter);
  }

  orbits
}

/// ### Day 6, Part Two
///
/// [https://adventofcode.com/2019/day/6#part2](https://adventofcode.com/2019/day/6#part2)
///
///
/// ### Examples
///
/// ```
/// ```
///
/// ### Solution
///
/// ⚠️ SPOILER ALERT ⚠️
///
/// ```
/// //use aoc_2019::day_06::{INPUT, input_generator, solve_part_2};
/// //assert_eq!(solve_part_2(input_generator(INPUT)), ());
/// ```
pub fn solve_part_2 (input_orbits: &Orbits) -> u16
{
  unimplemented!()
}
