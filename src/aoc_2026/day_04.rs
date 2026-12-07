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

//! ### Day 4: Perilous Pier
//!
//! <https://adventofcode.com/2026/day/4>
//!
//! The ever-growing train slowly rolls to a stop near an array
//! of shipping containers at the top secret North Pole
//! [port](https://en.wikipedia.org/wiki/Container_port).
//! Although these containers surely hold many useful things,
//! the Elves are specifically looking for a shipment of *parabolas*.
//!
//! The shipping containers are normally well-organized, but things
//! have fallen into mild disarray due to the recent weather.
//! Even the barcodes on the shipping containers have been
//! too damaged to read clearly!
//!
//! You'll need to repair the shipping container barcodes
//! before you can track down the parabolas.

/// You go to make a list of all of the existing barcodes, but one of the Elves
/// seems to have anticipated this situation and has already put together the list
/// (your puzzle input) for you.
pub const INPUT: &str = include_str!("../../input/2026/day04.txt");

solution_printer!(
    4,
    print_solution,
    input_generator,
    INPUT,
    solve_part_1,
    solve_part_2
);

/// ### Part One
///
/// Each line of text in the list represents a single *barcode*. Barcodes consist
/// of an ordered list of any of six colors:
/// *red* (`r`), *orange* (`o`), *yellow* (`y`), *green* (`g`), *blue* (`b`), and *violet* (`v`).
///
/// However, none of the barcodes are in good condition, and parts of the barcodes
/// can't be read at all; whenever a color can't be determined,
/// a question mark (`?`) is given instead.
///
/// For example:
///
/// ```text
/// rgbrgbrgbr
/// ?rv
/// o??v???y
/// ??bg?v??
/// ??b?????
/// ???
/// ```
///
/// Because of the damage, all of the barcodes need to be reprinted.
/// There is a barcode printer available, but it costs money to use
/// due to a licensing agreement nobody can quite remember.
///
/// Strangely, the barcode printer charges money *per instruction*
/// and *not* based on the length of the barcode being printed.
/// Each instruction consists of a single color, and once you push "print",
/// it will *repeat that list of instructions* until it has produced
/// a barcode of the desired length. (Once a barcode is printed,
/// the printer's memory is cleared automatically,
/// so you can't reuse instructions between barcodes.)
///
/// So, to produce the barcode `rgbrgbrgbr`, you *could* provide
/// the printer with the instructions `rgbrgbrgbr`, but that would
/// be more expensive than necessary. Instead, you'll need to give it
/// the *shortest sequence of instructions* possible. If you provide
/// the printer with merely `rgb`, then it will repeat that sequence
/// until the correct length is reached, producing exactly the desired
/// output of `rgbrgbrgbr` (the final `gb` or any future `rgb`s are cut off
/// automatically). So, the fewest instructions you could give the barcode
/// printer to produce `rgbrgbrgbr` is `3`.
///
/// The next barcode, `?rv`, contains an *illegible color*.
/// These colors probably weren't important anyway, so you can have
/// the barcode printer produce *any color you like* in those positions.
/// So, while instructions like `orv` would cause the barcode to produce output
/// matching the two known colors in the correct positions, you can be more efficient;
/// the instructions `vr` would cost only `2` and produce the barcode `vrv`
/// (cutting off the next `rvrvrvr...`), matching all of the known colors
/// in the barcode you're trying to replace.
///
/// The barcode `o??v???y` requires a minimum of *five* instructions
/// to reproduce, such as `ovyvo`. These instructions would cause
/// the barcode printer to produce `ovyvoovy`.
///
/// The barcode `??bg?v??` requires a minimum of *four* instructions;
/// one way to do this is with `bvbg`, producing `bvbgbvbg`.
///
/// The barcode `??b?????` requires a minimum of *one* instruction,
/// `b`, which produces `bbbbbbbb`.
///
/// The fully-illegible barcode `???` can be replaced by sending the printer
/// *any* instructions, so the minimum number of required instructions is *one*
/// (like, for example, `r`, which would produce `rrr`).
///
/// So, in this example, the total number of instructions required to produce
/// every barcode is `16` (3 + 2 + 5 + 4 + 1 + 1).
///
/// Figure out the fewest number of instructions required to reprint each barcode
/// in the list. *What is the total number of required instructions?*
///
/// ### Example inputs, and their corresponding expected outputs, as doctests
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_04::{input_generator, solve_part_1};
/// //          position 123456789a (base 16)
/// let example_input = "rgbrgbrgbr";
/// //        occurrence 1112223334 (base 16)
/// //     so far unique 1110000000 (bool)
/// //            repeat 1231231231 (base 16)
/// // rgb               rgbrgbrgbr yes
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 3);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_04::{input_generator, solve_part_1};
/// //          position 123 (base 16)
/// let example_input = "?rv";
/// //        occurrence _11 (base 16)
/// //     so far unique _11 (bool)
/// //            repeat _23 (base 16)
/// // rv                rvr
/// // vr                vrv yes
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 2);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_04::{input_generator, solve_part_1};
/// //          position 12345678 (base 16)
/// let example_input = "o??v???y";
/// //        occurrence 1__1___1 (base 16)
/// //     so far unique 1__1___1 (bool)
/// //            repeat 1__4___8 (base 16)
/// //
/// // At the *very least* the pattern must be as long as the unique number of colors. Here: 3.
/// //
/// // Pattern length: 3
/// //                   o?? v?? ?y <- overlapping "o" and "v" in position 1 for pattern length 3
/// // ovy               ovy ovy ov
/// // oyv               oyv oyv oy
/// //
/// // Pattern length: 4
/// //                   o??v ???y <- overlapping "v" and "y" in position 4 for pattern length 4
/// // ovyo              ...
/// //
/// // Pattern length: 5
/// //                   o??v? ??y <- groups not overlapping any "locked" colors
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 5);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_04::{input_generator, solve_part_1};
/// //          position 12345678 (base 16)
/// let example_input = "??bg?v??";
/// //        occurrence __11_1__ (base 16)
/// //     so far unique __11_1__ (bool)
/// //            repeat __34_6__ (base 16)
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 4);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_04::{input_generator, solve_part_1};
/// //          position 12345678 (base 16)
/// let example_input = "??b?????";
/// //        occurrence __1_____ (base 16)
/// //     so far unique __1_____ (bool)
/// //            repeat __3_____ (base 16)
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 1);
/// ```
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_04::{input_generator, solve_part_1};
/// //          position 123 (base 16)
/// let example_input = "???";
/// //        occurrence ___ (base 16)
/// //     so far unique ___ (bool)
/// //            repeat ___ (base 16)
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 1);
/// ```
///
/// ### Solution for given input file
///
/// (Input varies for different AoC users. This one is for the input file for my user.)
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_04::{INPUT, input_generator, solve_part_1};
/// assert_eq!(solve_part_1(&mut input_generator(INPUT)), 7954);
/// ```
pub fn solve_part_1<T>(input_barcodes: &mut T) -> Count
where
    T: Iterator<Item = Barcode>,
{
    let mut total_count = 0;
    'all_barcodes: for barcode in input_barcodes {
        'one_barcode: for match_len in 1..(barcode.len()) {
            let mut chunked_barcode: Vec<_> = barcode.chunks(match_len).collect();
            // Check all chunks against each-other and see if there are any
            // "conflicting" Some(...) values. (I.e. different colors for same positions.)
            'check_chunks: loop {
                // Take the last chunk. This way we know that the one taken is equal length or shorter than the others.
                //
                // For example, given [a,b,c,d,e,f,g]
                // and a chunk size ("match_len") of 3
                // we have [[a,b,c],[d,e,f],[g]], and so we:
                //   1) take [g] and compare it against [a,b,c], and then [g] against [d,e,f]
                //   2) take [d,e,f] and compare it against [a,b,c]
                //   3) take [a,b,c] and have nothing left to compare against
                //
                // Unwrap: The "for match_len ..." guarantees that barcode length is non-zero here
                let popped_chunk = chunked_barcode.pop().unwrap();
                // We look at length of remaining chunks to decide when to end the innermost loop.
                // (Point 3 in the above example.)
                if chunked_barcode.is_empty() {
                    break 'check_chunks;
                }
                //eprintln!("{match_len} {chunked_barcode:?} {popped_chunk:?}");

                // If there is conflict, continue with next chunking size for same barcode if there are any
                if conflicts(&chunked_barcode, popped_chunk) {
                    continue 'one_barcode;
                }
            }
            // If there were no conflicts, use this match_len value as Count for that barcode.
            {
                total_count += match_len;
                continue 'all_barcodes;
            }
        }
        // if no shorter pattern was found for this barcode, the minimal pattern length is the whole length of that barcode.
        total_count += barcode.len();
    }
    total_count
}

fn conflicts(chunked_barcode: &[&[Option<Color>]], popped_chunk: &[Option<Color>]) -> bool {
    for remaining_chunk in chunked_barcode {
        let pairs_to_compare = std::iter::zip(*remaining_chunk, popped_chunk);
        'compare_pairs: for (a, b) in pairs_to_compare {
            if a.is_none() || b.is_none() {
                // 'None' does not conflict with anything.
                // Our use of 'None' here corresponds to a '?' in the original barcodes input.
                continue 'compare_pairs;
            }
            if a != b {
                // Different desired colors in same position found.
                return true;
            }
        }
    }
    false
}

pub type Count = usize;
pub type Barcode = Vec<Option<Color>>;
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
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

/// Convert input string to typed data.
pub fn input_generator(input: &'static str) -> impl Iterator<Item = Barcode> {
    input
        .trim()
        .lines()
        .map(|l| l.chars().map(Color::from_char).collect())
}

/// ### Part Two
///
/// You give the Elves the barcode printer instructions, but there seems
/// to have been a miscommunication. That document they gave you wasn't a list
/// of barcodes - it was *one barcode*. They aren't sure how all the
/// random newlines got in there.
///
/// Start by removing all of the newlines in your document; this will leave you
/// with the actual, very long barcode that needs reprinting. For example,
/// suppose you were originally given this document:
///
/// ```text
/// rro??
/// ?g
/// ?g???
/// ??r?????
/// ??g?
/// ??
/// yy?v?o
/// ???v
/// b?g??
/// ?y??v?or
/// ????r?o
/// ??
/// ?????
/// ?r??v?r
/// ```
///
/// Removing the extra whitespace leaves you with this long barcode:
///
/// ```text
/// rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r
/// ```
///
/// You still need to find the shortest sequence of instructions which causes
/// the printer to eventually produce the barcode. In this example, this requires
/// a minimum of `16` instructions, such as `rrovbrgogryybvro`.
///
/// *What is the fewest number of instructions required to reprint the single giant barcode?*
///
/// ### Example inputs, and their corresponding expected outputs, as doctests
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_04::{input_generator, solve_part_2};
/// let example_input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
/// assert_eq!(solve_part_2(&mut input_generator(example_input)), 16);
/// ```
///
/// ### Solution for given input file
///
/// (Input varies for different AoC users. This one is for the input file for my user.)
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_04::{INPUT, input_generator, solve_part_2};
/// assert_eq!(solve_part_2(&mut input_generator(INPUT)), 1755);
/// ```
pub fn solve_part_2<T>(input_barcodes: &mut T) -> Count
where
    T: Iterator<Item = Barcode>,
{
    // FIXME: Would be nicer to have a separate input generator
    //        for pt. 2 that strips newlines right off the bat. But I'm lazy, so.
    let input_barcodes: Vec<_> = input_barcodes.collect();
    let input_barcode: Vec<_> = input_barcodes.concat();

    //eprintln!("{:?}", input_barcode);

    'the_barcode: for match_len in 1..(input_barcode.len()) {
        let mut chunked_barcode: Vec<_> = input_barcode.chunks(match_len).collect();
        // Check all chunks against each-other and see if there are any
        // "conflicting" Some(...) values. (I.e. different colors for same positions.)
        'check_chunks: loop {
            // Take the last chunk. This way we know that the one taken is equal length or shorter than the others.
            //
            // For example, given [a,b,c,d,e,f,g]
            // and a chunk size ("match_len") of 3
            // we have [[a,b,c],[d,e,f],[g]], and so we:
            //   1) take [g] and compare it against [a,b,c], and then [g] against [d,e,f]
            //   2) take [d,e,f] and compare it against [a,b,c]
            //   3) take [a,b,c] and have nothing left to compare against
            //
            // Unwrap: The "for match_len ..." guarantees that barcode length is non-zero here
            let popped_chunk = chunked_barcode.pop().unwrap();
            // We look at length of remaining chunks to decide when to end the innermost loop.
            // (Point 3 in the above example.)
            if chunked_barcode.is_empty() {
                break 'check_chunks;
            }
            //eprintln!("{match_len} {chunked_barcode:?} {popped_chunk:?}");

            // If there is conflict, continue with next chunking size for same barcode if there are any
            if conflicts(&chunked_barcode, popped_chunk) {
                continue 'the_barcode;
            }
        }
        // If there were no conflicts, use this match_len value as Count for that barcode.
        {
            return match_len;
        }
    }

    input_barcode.len()
}
