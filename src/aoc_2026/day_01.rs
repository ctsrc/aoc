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

//! ### Day 1: Dusty Shed
//!
//! <https://adventofcode.com/2026/day/1>
//!
//! "So, you know how we've been having such bad weather?" The Elf's hat
//! is almost blown off her head as she leads you further into the outskirts
//! of the North Pole complex. "The planes haven't been able to fly for a while,
//! which means we're getting quite low on supplies. If we don't get new parts
//! soon, we won't have time to make all the *presents for Christmas*!"
//!
//! She leads you around a corner and toward a building you've never been inside.
//! "Of course, we haven't always used planes." You almost trip over a long piece
//! of metal as she slowly pushes open a rusty door on the side of the building.
//! It takes your vision a few moments to adjust to the darkness; at first,
//! all you can make out is dust and cobwebs.
//!
//! "That brings us to our backup plan." You finally manage to resolve the large
//! machine in the middle of the room: it's a giant Christmas train! Elves are
//! hurriedly cleaning, organizing, loading, and otherwise preparing the train
//! for immediate departure.
//!
//! The Elf carefully leads you through the chaos. "There's an old rail network
//! that reaches enough of the important facilities near here to get us what we
//! need, if you're quick." Clearly, the Elves have already decided that
//! *you* will be going on this mission.
//!
//! To save Christmas, the Elves need *you* to
//! *return with the supplies they need by December 12th*.
//!
//! Collect stars by solving puzzles.  Two puzzles will be made available on each day;
//! the second puzzle is unlocked when you complete the first.  Each puzzle grants *one star*.
//! Good luck!

/// There are *only six more types of things* that the Elves need to find and load
/// on the train before it can depart. All of the crates, tanks, boxes, and bins are
/// labeled with the ID number of the type of thing they contain; the Elves have even
/// found *a list of each container's ID number* (your puzzle input) for you to reference.
pub const INPUT: &str = include_str!("../../input/2026/day01.txt");

use std::collections::HashMap;

solution_printer!(
    1,
    print_solution,
    input_generator,
    INPUT,
    solve_part_1,
    solve_part_2
);

/// ### Part One
///
/// Unfortunately, although there was clearly a careful inventory management system
/// at work here once, those records seem to have been lost, and so nobody remembers
/// what each ID actually means.
///
/// You approach a group of Elves searching for the *contraptions, gizmos, and apparatuses*.
/// They have had no luck searching through the hundreds of crates, but one of the Elves
/// seems to recall that they used to have *a lot* of apparatuses and gizmos *and* contraptions.
///
/// Maybe there's a faster way to find what they're looking for: identify the
/// *three most common* IDs in the list. For example:
///
/// ```text
/// 57
/// 57
/// 55
/// 57
/// 76
/// 78
/// 57
/// 45
/// 43
/// 78
/// 43
/// 76
/// 43
/// 78
/// 57
/// 45
/// 57
/// 76
/// 43
/// 43
/// 76
/// ```
///
/// In this list, the three most common IDs are `76`, `57`, and `43`.
/// Surely, these are the IDs for the gizmos, contraptions, and apparatuses!
/// (Multiplying these IDs together gives `186276`.)
///
/// Analyze your list of IDs.
/// *What do you get if you multiply together the three IDs which appear most often?*
///
/// ### Example inputs, and their corresponding expected outputs, as doctests
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_01::{input_generator, solve_part_1};
/// assert_eq!(solve_part_1(&mut input_generator("76\n57\n43")), 186276);
/// ```
///
/// ### Solution for given input file
///
/// (Input varies for different AoC users. This one is for the input file for my user.)
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_01::{INPUT, input_generator, solve_part_1};
/// assert_eq!(solve_part_1(&mut input_generator(INPUT)), 136963232);
/// ```
pub fn solve_part_1<T>(input_ids: &mut T) -> IdMul
where
    T: Iterator<Item = Id>,
{
    let mut counts: HashMap<Id, usize> = HashMap::new();
    for input_id in input_ids {
        counts
            .entry(input_id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    let mut counts: Vec<_> = counts.iter().collect();
    counts.sort_by(|a, b| a.1.cmp(b.1));
    //eprintln!("{:?}", counts);
    counts.into_iter().rev().take(3).fold(1, |acc, x| acc * x.0)
}

pub type Id = i64;
pub type IdMul = i64;

/// Convert input string to typed data.
pub fn input_generator(input: &'static str) -> impl Iterator<Item = Id> {
    input.lines().map(|id_str| id_str.parse::<Id>().unwrap())
}

/// ### Part Two
///
/// That worked perfectly! The Elves quickly locate
/// all the contraptions, apparatuses, and gizmos they need.
///
/// While they're loaded onto the train, you go to help the Elves
/// looking for the remaining three types of things they need:
/// *thingamabobs, thingamajigs, and screws*. One of the Elves vaguely recalls
/// her grandfather complaining about how he had to walk all the way
/// across the shed every time he needed a thingamajig, thingamabob, *or* a screw,
/// since there were always so few containers of each.
///
/// This time, you'll need to identify the *three least common* IDs in the list.
/// In the example list above, the three least common IDs are `45`, `78`, and `55`;
/// these multiply together to produce *`193050`*.
///
/// Analyze your list of IDs again.
/// *What do you get if you multiply together the three IDs which appear least often?*
///
/// ### Example inputs, and their corresponding expected outputs, as doctests
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_01::{input_generator, solve_part_2};
/// assert_eq!(solve_part_2(&mut input_generator("45\n78\n55")), 193050);
/// ```
///
/// ### Solution for given input file
///
/// (Input varies for different AoC users. This one is for the input file for my user.)
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_01::{INPUT, input_generator, solve_part_2};
/// assert_eq!(solve_part_2(&mut input_generator(INPUT)), 482478000);
/// ```
pub fn solve_part_2<T>(input_ids: &mut T) -> IdMul
where
    T: Iterator<Item = Id>,
{
    let mut counts: HashMap<Id, usize> = HashMap::new();
    for input_id in input_ids {
        counts
            .entry(input_id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    let mut counts: Vec<_> = counts.iter().collect();
    counts.sort_by(|a, b| a.1.cmp(b.1));
    counts.into_iter().take(3).fold(1, |acc, x| acc * x.0)
}
