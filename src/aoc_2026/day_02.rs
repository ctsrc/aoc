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
use std::collections::HashMap;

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
/// <https://adventofcode.com/2026/day/2>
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
#[derive(Debug, Eq, PartialEq, Hash)]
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
/// Unfortunately, you've confirmed the Elves' suspicions:
/// this program simply *won't take the robot far enough*.
///
/// The Elves would just give the robot a longer program,
/// but some of the keys on their keyboard are broken,
/// so they can't type the letters they need.
/// The only thing they can do is *rearrange the colors in the existing program*.
///
/// However, they do know a trick for making the robot travel long distances.
/// Whenever the robot is about to move, it should always get the instruction
/// that would *cause it to move the furthest*. So, if the robot is
/// at an *orange* waypoint, it would be best if the robot's next instruction
/// were `o` (for distance 6); if there aren't any `o` instructions left,
/// the next-best instruction would be `r` (for distance 5), and so on.
///
/// So, your job is to rearrange the colors in the robot's program
/// so that each color causes the robot to move as far as possible.
/// For example, suppose the robot had an initial program of `rybryb`:
///
///   - The robot starts at a *red* waypoint.
///   - The first instruction in the rearranged program could be `r` (distance 6),
///     `y` (distance 2), or `b` (distance 4), so the first instruction should be `r`.
///   - The next instruction could again be `r` (distance 6), `y` (distance 2),
///     or `b` (distance 4), so the next instruction should be `r`.
///   - Next, there are no more `r` instructions left to use;
///     the options are `y` (distance 2) or `b` (distance 4).
///     So, the next instruction should be `b`.
///   - Now, the options are `b` (distance 6) or `y` (distance 4),
///     so the next instruction should again be `b`.
///   - Finally, the only instructions left are all `y`,
///     so the last two instructions will both be `y` (distance 4, then distance 6).
///
/// So, the program `rybryb` could be rearranged into `rrbbyy`, giving a total distance of `32`.
///
/// Here are a few more examples:
///
///   - The program `vrvbvg` could be rearranged into `rvvvbg`, a total distance of `33`.
///   - The program `groovyyoyo` could be rearranged for a total distance of `55`.
///   - The program `roygbvroygbvroygbv` could be rearranged for a total distance of `103`.
///
/// Use the Elves' trick to rearrange the instructions in the program. Starting at a red waypoint,
/// *what distance would the rearranged program cause the robot to travel?*
///
/// ### Examples
///
/// ```
/// use codetrotter_aoc_solutions::aoc_2026::day_02::{input_generator, solve_part_2};
/// assert_eq!(solve_part_2(&mut input_generator("rybryb")), 32);
/// ```
///
/// ```
/// use codetrotter_aoc_solutions::aoc_2026::day_02::{input_generator, solve_part_2};
/// assert_eq!(solve_part_2(&mut input_generator("vrvbvg")), 33);
/// ```
///
/// ```
/// use codetrotter_aoc_solutions::aoc_2026::day_02::{input_generator, solve_part_2};
/// assert_eq!(solve_part_2(&mut input_generator("groovyyoyo")), 55);
/// ```
///
/// ```
/// use codetrotter_aoc_solutions::aoc_2026::day_02::{input_generator, solve_part_2};
/// assert_eq!(solve_part_2(&mut input_generator("roygbvroygbvroygbv")), 103);
/// ```
///
/// ### Solution
///
/// ⚠️ SPOILER ALERT ⚠️
///
/// ```
/// use codetrotter_aoc_solutions::aoc_2026::day_02::{INPUT, input_generator, solve_part_2};
/// assert_eq!(solve_part_2(&mut input_generator(INPUT)), 5455);
/// ```
pub fn solve_part_2<T>(target_waypoints: &mut T) -> Distance
where
    T: Iterator<Item = Color>,
{
    // The greatest distance is ordering "rvbgyo" as we see hinted in a couple of the examples.

    // Count number of occurrences of each waypoint color.
    let mut counts: HashMap<Color, usize> = HashMap::new();
    for target_waypoint in target_waypoints {
        counts
            .entry(target_waypoint)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let red_count = *counts.entry(Color::Red).or_default();
    let red_distance = red_count * 6; // 6 steps for each repetition of same color

    // The rest of this is so silly and ugly, lol. I'm sorry, ok? 😅..

    let violet_count = *counts.entry(Color::Violet).or_default();
    let violet_distance;
    if violet_count > 0 {
        // If preceded by red, the distance to the first violet is 5.
        // After that it's 6 steps for each repetition of same color.
        if red_count > 0 {
            violet_distance = 5 + (violet_count - 1) * 6;
        }
        // otherwise, violet is the first color. But the distance
        // from starting position which is always red is still the same.
        else {
            violet_distance = 5 + (violet_count - 1) * 6; // Yes, I know it's the same line as above. Bear with me.
        }
    } else {
        violet_distance = 0;
    }

    let blue_count = *counts.entry(Color::Blue).or_default();
    // It gets worse. hahaha. I know this looks bad, ok? 🤪
    // Let me make something better later. At least some kind of actual table or something.
    let blue_distance;
    if blue_count > 0 {
        // If preceded by violet, the distance to the first blue is 5.
        if violet_count > 0 {
            blue_distance = 5 + (blue_count - 1) * 6;
        } else {
            // Preceded by red. Distance from red to blue is 4.
            blue_distance = 4 + (blue_count - 1) * 6;
        }
    } else {
        blue_distance = 0;
    }

    // And it goes on and on like that with more and more hardcoded ugliness.
    // Look I already said I'm sorry :P

    let green_count = *counts.entry(Color::Green).or_default();
    let green_distance;
    if green_count > 0 {
        // If preceded by blue, the distance to the first green is 5.
        if blue_count > 0 {
            green_distance = 5 + (green_count - 1) * 6;
        }
        // If preceded by violet, the distance to the first green is 4.
        else if violet_count > 0 {
            green_distance = 4 + (green_count - 1) * 6;
        } else {
            // Preceded by red. Distance from red to green is 3.
            green_distance = 3 + (green_count - 1) * 6;
        }
    } else {
        green_distance = 0;
    }
    let yellow_count = *counts.entry(Color::Yellow).or_default();
    let yellow_distance;
    if yellow_count > 0 {
        // If preceded by green, the distance to the first yellow is 5.
        if green_count > 0 {
            yellow_distance = 5 + (yellow_count - 1) * 6;
        }
        // If preceded by blue, the distance to the first yellow is 4.
        else if blue_count > 0 {
            yellow_distance = 4 + (yellow_count - 1) * 6;
        }
        // If preceded by violet, the distance to the first yellow is 3.
        else if violet_count > 0 {
            yellow_distance = 3 + (yellow_count - 1) * 6;
        } else {
            // Preceded by red. Distance from red to yellow is 2.
            yellow_distance = 2 + (yellow_count - 1) * 6;
        }
    } else {
        yellow_distance = 0;
    }
    let orange_count = *counts.entry(Color::Orange).or_default();
    let orange_distance;
    if orange_count > 0 {
        // If preceded by yellow, the distance to the first orange is 5.
        if yellow_count > 0 {
            orange_distance = 5 + (orange_count - 1) * 6;
        }
        // If preceded by green, the distance to the first orange is 4.
        else if green_count > 0 {
            orange_distance = 4 + (orange_count - 1) * 6;
        }
        // If preceded by blue, the distance to the first orange is 3.
        else if blue_count > 0 {
            orange_distance = 3 + (orange_count - 1) * 6;
        }
        // If preceded by violet, the distance to the first orange is 2.
        else if violet_count > 0 {
            orange_distance = 2 + (orange_count - 1) * 6;
        } else {
            // Preceded by red. Distance from red to orange is 1.
            orange_distance = 1 + (orange_count - 1) * 6;
        }
    } else {
        orange_distance = 0;
    }

    let sum_distance = red_distance
        + violet_distance
        + blue_distance
        + green_distance
        + yellow_distance
        + orange_distance;

    sum_distance.try_into().unwrap()
}
