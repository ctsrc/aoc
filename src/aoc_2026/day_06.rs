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

//! ### Day 6: Obscured Airfield
//!
//! Visibility from the storms is so bad that you don't even notice the towering
//! [control tower](https://en.wikipedia.org/wiki/Air_traffic_control#Airport_traffic_control_tower)
//! until you're almost right next to it. Although there haven't been any planes
//! in or out recently, an entire delivery of *pixie dust* is still here
//! from one of the last planes that made it in. Since it's not a very safe
//! substance to handle, the Elves shoo you away while they transfer it to the train.

use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};

/// Because no planes are flying, the airfield staff are taking this opportunity
/// to install a completely new airfield lighting system. The lighting system is
/// a *large, square grid of lights*; each light is connected to the orthogonally
/// (not diagonally) adjacent lights by *wires*.
///
/// There's just one problem: the lighting system is currently *all tangled up*,
/// and the Elves are having trouble untangling it. Fortunately, it comes with
/// an *instruction manual* (your puzzle input) which describes
/// *which lights are connected* to which other lights.
pub const INPUT: &str = include_str!("../../input/2026/day06.txt");

solution_printer!(
    6,
    print_solution,
    input_parser,
    INPUT,
    solve_part_1,
    solve_part_2
);

/// ### Part One
///
/// For example, suppose you had the following instruction manual:
///
/// ```text
/// 7-8
/// 6-9,8
/// 1-4,6
/// 5-7,6,2
/// 9-2,4
/// 3-1
/// 8-3
/// ```
///
/// Each line of text contains the ID of a light, a dash, and then
/// a comma-separated list of other light IDs that the first light
/// is connected to. So, the line `7-8` means "light `7` is connected to light `8`",
/// while the line `5-7,6,2` means "light `5` is connected to light `7`, light `6`, and light `2`"
/// (but says nothing about whether lights `7`, `6`, or `2` are connected with each other).
/// Connections aren't directional; `1-2` means the same thing as `2-1`.
///
/// Visually, the above example unfolds into the following shape:
///
/// ```text
/// 4--9--2
/// |  |  |
/// 1--6--5
/// |  |  |
/// 3--8--7
/// ```
///
/// To begin, the Elves would like to know the ID of the light which is
/// *exactly in the middle of the grid*. In the above example,
/// the ID of the light in the middle of the grid is `6`.
///
/// Analyze the wire connections described in the instruction manual.
/// *What is the ID of the light which is exactly in the middle of the grid?*
///
/// ### Example inputs, and their corresponding expected outputs, as doctests
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_06::{input_parser, solve_part_1};
/// let example_input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
/// assert_eq!(solve_part_1(&mut input_parser(example_input)), 6);
/// ```
///
/// ### Additional examples, added by us (not part of original puzzle text)
///
/// ```text
///  4--20--23--24--10
///  |   |   |   |   |
///  6---2--16--21---8
///  |   |   |   |   |
/// 12---9--17---1--15
///  |   |   |   |   |
/// 22---3--11---5--18
///  |   |   |   |   |
/// 25--13---7--14--19
/// ```
///
/// ```text
/// 14-5,19
/// 1-15
/// 21-1,8,16,24
/// 8-15,10
/// 24-10
/// 23-24
/// 16-23
/// 9-12,3
/// 22-12,3,25
/// 13-7,25,3
/// 11-3,7
/// 7-14
/// 4-20
/// 20-23,2
/// 2-6,16,9
/// 6-12,4
/// 17-16,1,11,9
/// 1-5
/// 5-11
/// 18-15,19,5
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_06::{input_parser, solve_part_1};
/// let example_input = "14-5,19\n1-15\n21-1,8,16,24\n8-15,10\n24-10\n23-24\n16-23\n9-12,3\n22-12,3,25\n13-7,25,3\n11-3,7\n7-14\n4-20\n20-23,2\n2-6,16,9\n6-12,4\n17-16,1,11,9\n1-5\n5-11\n18-15,19,5";
/// assert_eq!(solve_part_1(&mut input_parser(example_input)), 17);
/// ```
///
/// ```text
/// 36--13--45--32--31--19--24
///  |   |   |   |   |   |   |
///  1--15--16--40--20--12--39
///  |   |   |   |   |   |   |
///  4--46---7--35---6--37--18
///  |   |   |   |   |   |   |
/// 21--49--28---3--33--41---8
///  |   |   |   |   |   |   |
/// 43--30---5--34--14--38--25
///  |   |   |   |   |   |   |
/// 10--26--44--27--11---2---9
///  |   |   |   |   |   |   |
/// 17--47--23--22--29--42--48
/// ```
///
/// ```text
/// 47-17,23
/// 43-10
/// 17-10
/// 27-34,44,11,22
/// 29-11,42,22
/// 48-9,42
/// 2-11,9,42
/// 14-33,34,11
/// 34-3
/// 5-28,34,44
/// 30-43,49,5,26
/// 21-4,43
/// 49-21,28
/// 3-33,35,28
/// 46-4,49
/// 7-46,16,35
/// 1-15,4
/// 15-13,16,46
/// 45-13,32,16
/// 41-37,8,38,33
/// 8-18,25
/// 37-6,12,18
/// 24-19,39
/// 44-23
/// 39-18
/// 12-39
/// 19-31,12
/// 6-20,33,35
/// 20-40,31,12
/// 31-32
/// 25-38,9
/// 38-14,2
/// 40-32,16,35
/// 36-1
/// 13-36
/// 7-28
/// 26-10,44,47
/// 23-22
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_06::{input_parser, solve_part_1};
/// let example_input = "47-17,23\n43-10\n17-10\n27-34,44,11,22\n29-11,42,22\n48-9,42\n2-11,9,42\n14-33,34,11\n34-3\n5-28,34,44\n30-43,49,5,26\n21-4,43\n49-21,28\n3-33,35,28\n46-4,49\n7-46,16,35\n1-15,4\n15-13,16,46\n45-13,32,16\n41-37,8,38,33\n8-18,25\n37-6,12,18\n24-19,39\n44-23\n39-18\n12-39\n19-31,12\n6-20,33,35\n20-40,31,12\n31-32\n25-38,9\n38-14,2\n40-32,16,35\n36-1\n13-36\n7-28\n26-10,44,47\n23-22";
/// assert_eq!(solve_part_1(&mut input_parser(example_input)), 3);
/// ```
///
/// ### Solution for given input file
///
/// (Input varies for different AoC users. This one is for the input file for my user.)
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_06::{INPUT, input_parser, solve_part_1};
/// assert_eq!(solve_part_1(&mut input_parser(INPUT)), 1024);
/// ```
pub fn solve_part_1<T>(light_connection_inputs: &mut T) -> LightID
where
    T: Iterator<Item = (LightID, Vec<LightID>)>,
{
    let mut by_lengths: BTreeMap<usize, BTreeMap<_, _>> = BTreeMap::new();
    for (a, bs) in light_connection_inputs {
        //eprintln!("{a}, {bs:?}");
        let cur_len = bs.len();
        by_lengths
            .entry(cur_len)
            .and_modify(|t| {
                t.insert(a, bs.clone());
            })
            .or_insert([(a, bs)].into());
    }

    //eprintln!("By lengths: {by_lengths:#?}");

    let corners = by_lengths.get(&2).expect("there has to be corners");
    // Only 3x3 and bigger has sides and interior. That's ok, we assume input is at least that big.
    let sides = by_lengths.get(&3).expect("there has to be sides");
    let interior = by_lengths.get(&4).expect("there has to be interior");
    // We don't allow any more connections than 2 (corners), 3 (sides), or 4 (interior).
    assert!(by_lengths.keys().eq([2, 3, 4].iter()));

    // 3x3 requires no further work to identify which one is in the middle.
    // The entire interior of 3x3 is a single light.
    if interior.len() == 1 {
        return *interior.keys().next().unwrap();
    }

    // Organize lights into "rings" of the square, starting with outermost one.
    let mut rings = BTreeMap::new();

    let mut cur_ring_num = 0;
    {
        let mut cur_ring: Vec<_> = corners.keys().chain(sides.keys()).copied().collect();
        cur_ring.sort();
        rings.insert(cur_ring_num, cur_ring);
    }

    let prev_ring = rings.get(&cur_ring_num).unwrap();
    cur_ring_num += 1;
    {
        let mut cur_ring = vec![];
        for bs in sides.values() {
            for b in bs {
                if !cur_ring.contains(b) && prev_ring.binary_search(b).is_err() {
                    cur_ring.push(*b);
                }
            }
        }
        cur_ring.sort();
        rings.insert(cur_ring_num, cur_ring);
    }

    loop {
        let prev_prev_ring = rings.get(&(cur_ring_num - 1)).unwrap();
        let prev_ring = rings.get(&cur_ring_num).unwrap();
        cur_ring_num += 1;

        let mut cur_ring = vec![];
        for light in prev_ring {
            let neighbors = interior.get(light).unwrap();
            for neighbor in neighbors {
                if !cur_ring.contains(neighbor)
                    && prev_ring.binary_search(neighbor).is_err()
                    && prev_prev_ring.binary_search(neighbor).is_err()
                {
                    cur_ring.push(*neighbor);
                }
            }
        }
        if cur_ring.len() == 1 {
            return cur_ring[0];
        } else if cur_ring.is_empty() {
            panic!("Invalid input! Unreachable with odd-number length sides and complete mapping.");
        }
        cur_ring.sort();
        //eprintln!("Curr ring: {cur_ring:?}");
        rings.insert(cur_ring_num, cur_ring);
    }
}

pub type LightID = u64;

/// Convert input string to typed data.
pub fn input_parser(
    light_connections_input: &'static str,
) -> impl Iterator<Item = (LightID, Vec<LightID>)> {
    let mut light_connections = BTreeMap::new();
    for light_connection_line in light_connections_input.lines() {
        let (a, bs) = light_connection_line.split_once('-').unwrap();
        let a: LightID = a.parse().unwrap();
        for b in bs.split(',') {
            let b: LightID = b.parse().unwrap();

            light_connections
                .entry(a)
                .and_modify(|v: &mut Vec<LightID>| v.push(b))
                .or_insert(vec![b]);
            light_connections
                .entry(b)
                .and_modify(|v: &mut Vec<LightID>| v.push(a))
                .or_insert(vec![a]);
        }
    }
    //eprintln!("{light_connections:?}");
    //eprintln!("Length: {}", light_connections.len());
    light_connections.into_iter()
}

pub type Xcoord = usize;
pub type Ycoord = usize;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Coords(pub Xcoord, pub Ycoord);

impl Display for Coords {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.0, self.1)
    }
}

/// ### Part Two
///
/// Based on your analysis, the Elves start to untangle the giant grid of lights
/// and wires. Directly connected lights are all the same distance apart,
/// and the wires neatly form squares with lights at the corners.
/// However, they quickly realize a new problem:
/// they don't know the correct orientation for the grid!
///
/// Fortunately, the lighting system also comes with a method that can be used
/// to set up the grid in exactly the correct orientation by putting the lights
/// with IDs `1`, `2`, and `3` at specific
/// [coordinates](https://en.wikipedia.org/wiki/Cartesian_coordinate_system):
///
///   - The light with ID `1` goes at coordinates `47,30`.
///   - The light with ID `2` goes at coordinates `29,59`.
///   - The light with ID `3` goes at coordinates `56,35`.
///
/// After flipping and rotating the grid appropriately to line up those lights
/// at the necessary positions, the lighting system is correctly oriented.
///
/// In the above example, if you were to instead
/// place the light with ID `1` at `11,20`,
/// place the light with ID `2` at `10,22`,
/// and place the light with ID `3` at `12,20`,
/// then the light with ID `7` would end up at coordinates `12,22`.
/// (This example uses much smaller coordinates for light IDs `1`, `2`, and `3`
/// because it unfolds into a much smaller shape than your actual input.
/// Your actual input should use the three coordinates in the list above.)
///
/// Once the lighting system is correctly positioned,
/// *what are the coordinates of the light with ID `2026`?*
///
/// ### Example inputs, and their corresponding expected outputs, as doctests
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_06::{Coords, input_parser, solve_part_2};
/// let example_input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
/// assert_eq!(
///     solve_part_2(&mut input_parser(example_input)),
///     Coords(12, 22)
/// );
/// ```
///
/// ### Solution for given input file
///
/// (Input varies for different AoC users. This one is for the input file for my user.)
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_06::{INPUT, input_parser, solve_part_2};
/// //assert_eq!(solve_part_2(&mut input_parser(INPUT)), unimplemented!());
/// ```
pub fn solve_part_2<T>(light_connection_inputs: &mut T) -> Coords
where
    T: Iterator<Item = (LightID, Vec<LightID>)>,
{
    let mut by_lengths: BTreeMap<usize, BTreeMap<_, _>> = BTreeMap::new();
    for (a, bs) in light_connection_inputs {
        let cur_len = bs.len();
        by_lengths
            .entry(cur_len)
            .and_modify(|t| {
                t.insert(a, bs.clone());
            })
            .or_insert([(a, bs)].into());
    }

    let corners = by_lengths.get(&2).expect("there has to be corners");
    let sides = by_lengths.get(&3).expect("there has to be sides");
    let interior = by_lengths.get(&4).expect("there has to be interior");
    // We don't allow any more connections than 2 (corners), 3 (sides), or 4 (interior).
    assert!(by_lengths.keys().eq([2, 3, 4].iter()));

    eprintln!("Corners:  {corners:?}");
    eprintln!("Sides:    {sides:?}");
    eprintln!("Interior: {interior:?}");

    todo!()
}
