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

solution_printer!(
    2,
    print_solution,
    input_generator,
    INPUT,
    solve_part_1,
    solve_part_2
);

pub const INPUT: &str = include_str!("../../input/2026/day2.txt");

/// ### Day 2: Fulminating Farmland
///
/// You ride the train to its first stop: a large farm surrounded by fields.
/// The Elves explain that you're not actually here for anything the farm grows;
/// apparently, this farm also collects *thunder* from passing storms.
/// This explains the surprisingly rumbly crates being loaded onto the train.
///
/// In an attempt to distance yourself from the noise, you take a walk
/// and explore some of the farm. After a few minutes, you come across some Elves
/// tinkering with an interesting-looking *robot*.
///
/// From a brief conversation, you learn that the robot's job is to follow
/// a long series of colorful *waypoints*, automatically watering, fertilizing,
/// and weeding as it travels. The Elves are trying to figure out *how far*
/// the robot's current program will take it.
///
/// The waypoints appear in a repeating pattern of six colors:
/// *red* (`r`), *orange* (`o`), *yellow* (`y`), *green* (`g`), *blue* (`b`), and *violet* (`v`).
/// The robot starts at a *red* waypoint. So, the first few waypoints look like this:
///
/// ```text
/// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv...
/// ```
///
/// The robot has a *program* (your puzzle input) which tells it which color
/// of waypoint to go to next. The robot always goes to the very next waypoint
/// of the indicated color. So, if the robot were at a *red* waypoint,
/// an instruction of `o` would cause it to travel a distance of `1`
/// (to the waypoint directly in front of it), while an instruction of `r`
/// would cause it to travel a distance of `6`
/// before it found the next *red* waypoint.
///
/// For example, using `^` to mark the robot's current position,
/// suppose the robot had a program of `obbvb`:
///
/// ```text
/// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
/// ^ initial robot position
///
/// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
///  ^ robot travels distance 1 to next orange waypoint
///
/// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
///     ^ robot travels distance 3 to next blue waypoint
///
/// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
///           ^ robot travels distance 6 to next blue waypoint
///
/// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
///            ^ robot travels distance 1 to next violet waypoint
///
/// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
///                 ^ robot travels distance 5 to next blue waypoint
/// ```
///
/// After these instructions, the robot has traveled a total distance of `16`.
///
/// Here are a few more examples:
///
///   - A robot with program `roygbv` would travel a total distance of `11`.
///   - A robot with program `vbgyor` would travel a total distance of `30`.
///   - A robot with program `vvvvvv` would travel a total distance of `35`.
///
/// However, the robot's actual program is much longer.
/// *Starting at a red waypoint, what distance would the program cause the robot to travel?*
///
/// ### Examples
///
/// ```
/// use codetrotter_aoc_solutions::aoc_2026::day_02::{input_generator, solve_part_1};
/// assert_eq!(solve_part_1(&mut input_generator("obbvb")), 16);
/// ```
///
/// ```
/// use codetrotter_aoc_solutions::aoc_2026::day_02::{input_generator, solve_part_1};
/// assert_eq!(solve_part_1(&mut input_generator("roygbv")), 11);
/// ```
///
/// ```
/// use codetrotter_aoc_solutions::aoc_2026::day_02::{input_generator, solve_part_1};
/// assert_eq!(solve_part_1(&mut input_generator("vbgyor")), 30);
/// ```
///
/// ```
/// use codetrotter_aoc_solutions::aoc_2026::day_02::{input_generator, solve_part_1};
/// assert_eq!(solve_part_1(&mut input_generator("vvvvvv")), 35);
/// ```
///
/// ### Solution
///
/// ⚠️ SPOILER ALERT ⚠️
///
/// ```
/// use codetrotter_aoc_solutions::aoc_2026::day_02::{INPUT, input_generator, solve_part_1};
/// assert_eq!(solve_part_1(&mut input_generator(INPUT)), 3225);
/// ```
pub fn solve_part_1<T>(target_waypoints: &mut T) -> Distance
where
    T: Iterator<Item = Color>,
{
    let waypoints = [
        // Starts off with red first
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ]
    .iter()
    .cycle();

    let mut waypoints_it = waypoints.into_iter();
    let mut curr_waypoint = waypoints_it.next().unwrap();
    let mut dist = 0;

    for target_waypoint in target_waypoints {
        // Skip current waypoint if we are already standing on top of the one we are looking for,
        // prior to having moved any steps.
        if target_waypoint == *curr_waypoint {
            curr_waypoint = waypoints_it.next().unwrap();
            dist += 1;
        }

        // Find the distance to said next waypoint
        loop {
            //eprintln!("{} {:?} {:?}", dist, target_waypoint, curr_waypoint);
            if target_waypoint == *curr_waypoint {
                break;
            }

            curr_waypoint = waypoints_it.next().unwrap();
            dist += 1;
        }
    }

    dist
}

pub type Distance = i64;
#[derive(Debug, Eq, PartialEq)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
impl Color {
    fn from_char(c: char) -> Option<Color> {
        match c {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            _ => None,
        }
    }
}

pub fn input_generator(input: &'static str) -> impl Iterator<Item = Color> {
    input
        .trim()
        .chars()
        .map(|color_char| Color::from_char(color_char).unwrap())
}

/// ### Part Two
///
/// ### Examples
///
/// ```
/// use codetrotter_aoc_solutions::aoc_2026::day_02::{input_generator, solve_part_2};
/// assert_eq!(solve_part_2(&mut input_generator(unimplemented!())), panic!("Not yet solved"));
/// ```
///
/// ### Solution
///
/// ⚠️ SPOILER ALERT ⚠️
///
/// ```
/// use codetrotter_aoc_solutions::aoc_2026::day_02::{INPUT, input_generator, solve_part_2};
/// assert_eq!(solve_part_2(&mut input_generator(INPUT)), panic!("Not yet solved"));
/// ```
pub fn solve_part_2<T>(_target_waypoints: &mut T) -> Distance
where
    T: Iterator<Item = Color>,
{
    unimplemented!()
}
