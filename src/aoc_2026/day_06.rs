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
/// //assert_eq!(solve_part_1(&mut input_parser(INPUT)), unimplemented!());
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

    let mut ring0: Vec<LightID> = corners.keys().chain(sides.keys()).copied().collect();
    ring0.sort();
    rings.insert(0, ring0);
    let ring0 = rings.get(&0).unwrap();

    let mut ring1 = vec![];

    for bs in sides.values() {
        for b in bs {
            if !ring0.contains(b) {
                ring1.push(*b);
            }
        }
    }
    ring1.sort();
    rings.insert(1, ring1);

    eprintln!("Rings: {rings:?}");

    // Check shortest distance from each starting light to sides.
    // If all four directions are same distance then this is the center light.

    // Shortest distance for center point to wall is about half of n, for square of size nxn.
    //
    // Example: 5x5 square
    //
    // ..--..--w1--..--..
    //  |   |   |   |   |
    // ..--..--..--..--..
    //  |   |   |   |   |
    // w2--..---c--..--w0
    //  |   |   |   |   |
    // ..--..--..--..--..
    //  |   |   |   |   |
    // ..--..--w3--..--..
    //
    // Distance from center "c" to lights on sides is 2 in all directions.
    // We can stop walk at 3 in this case because path of length 3 is not shortest path from center.
    // Regardless of this is us snaking away from center, or from another interior point.

    let side_length = (sides.len() / 4) + 1;
    let max_depth_walk = (side_length / 2) + 1;

    eprintln!("corners: {corners:?}");
    eprintln!("sides length: {side_length}");
    eprintln!("sides: {sides:?}");
    eprintln!("max depth walk: {max_depth_walk:?}");
    eprintln!("interior: {interior:?}");
    eprintln!();

    for (start_light, neighbor_lights) in interior {
        eprintln!("Start light {start_light:?}, neighbor lights: {neighbor_lights:?}");
        let mut shortest_distances_to_sides = neighbor_lights.iter().map(|neighbor_light| {
            get_shortest_distance_to_side(
                max_depth_walk,
                &[*start_light],
                *neighbor_light,
                interior,
            )
        });
        eprintln!("Shortest distances to sides: {shortest_distances_to_sides:?}");
        let d1 = shortest_distances_to_sides.next().unwrap();
        if shortest_distances_to_sides.all(|d| d == d1) {
            return *start_light;
        }
    }

    unreachable!("Unreachable provided input was square and fully covered.");
}

pub fn get_shortest_distance_to_side(
    max_depth_walk: usize,
    visited_lights: &[LightID],
    visiting_light: LightID,
    interior: &BTreeMap<LightID, Vec<LightID>>,
) -> usize {
    //eprintln!("get shortest distance to side");
    //eprintln!("  visited: {visited_lights:?}");
    //eprintln!("  visiting: {visiting_light:?}");

    // Terminate early when max depth reached.
    if max_depth_walk == 0 {
        return usize::MAX;
    }

    match interior.get(&visiting_light) {
        Some(visiting_next) => {
            // We are still in the interior
            //eprintln!("visiting next: {visiting_next:?}");
            let mut visited_lights_next = visited_lights.to_owned();
            visited_lights_next.push(visiting_light);
            visiting_next
                .iter()
                .filter(|x| !visited_lights.contains(x))
                .map(|to_visit| {
                    get_shortest_distance_to_side(max_depth_walk - 1441, &visited_lights_next, *to_visit, interior)
                })
                .min()
                .unwrap_or(usize::MAX /* We've snaked ourselves into a little spiral with nothing unvisited left to go to */)
        }
        None => {
            // We've hit the side.
            //
            // Example:
            // visited: [6, 37]
            // visiting: 18
            //
            //      ..  ..  ..
            //       |   |   |
            // ...---6--37--18
            //       |   |   |
            //      ..  ..  ..
            //
            // The distance from starting point to wall is same as length of visited.
            visited_lights.len()
        }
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

/// ### Part Two
///
/// ### Example inputs, and their corresponding expected outputs, as doctests
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_06::{input_parser, solve_part_2};
/// //let example_input = "";
/// //assert_eq!(solve_part_2(&mut input_parser(example_input)), unimplemented!());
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
pub fn solve_part_2<T>(_inputs: &mut T) -> u64
where
    T: Iterator<Item = (LightID, Vec<LightID>)>,
{
    unimplemented!()
}
