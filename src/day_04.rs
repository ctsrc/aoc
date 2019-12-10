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

//! ## Day 4: Secure Container
//!
//! [https://adventofcode.com/2019/day/4](https://adventofcode.com/2019/day/4)
//!
//! You arrive at the Venus fuel depot only to discover it's protected by a password.
//! The Elves had written the password on a sticky note, but someone threw it out.
//!
//! However, they do remember a few key facts about the password:
//!
//!   * It is a six-digit number.
//!   * The value is within the range given in your puzzle input.
//!   * Two adjacent digits are the same (like `22` in `122345`).
//!   * Going from left to right, the digits never decrease;
//!     they only ever increase or stay the same (like `111123` or `135679`).
//!
//! Other than the range rule, the following are true:
//!
//!   * `111111` meets these criteria (double `11`, never decreases).
//!   * `223450` does not meet these criteria (decreasing pair of digits `50`).
//!   * `123789` does not meet these criteria (no double).
//!
//! *How many different passwords* within the range given in your puzzle input
//! meet these criteria?

use std::ops::RangeInclusive;
use aoc_runner_derive::{aoc_generator, aoc};

#[aoc_generator(day4)]
pub fn input_generator (input: &str) -> RangeInclusive<u32>
{
  let ends: Vec<_> = input.split('-').map(|n_str| n_str.parse::<u32>().unwrap()).collect();
  let (low, high) = (ends[0], ends[1]);
  low..=high
}

fn does_number_satisfy_conditions (n: u32) -> bool
{
  let digits: Vec<_> = (0..6).rev().map(|i| (n / 10_u32.pow(i)) % 10).collect();

  let mut did_any_digit_repeat = false;
  let mut prev_digit = digits[0];
  for digit in digits.iter().skip(1)
  {
    if *digit  < prev_digit { return false; }
    if *digit == prev_digit { did_any_digit_repeat = true; }
    prev_digit = *digit;
  }

  did_any_digit_repeat
}

#[aoc(day4, part1)]
pub fn solve_part_1 (input_range: &RangeInclusive<u32>) -> usize
{
  let input_range = input_range.clone();
  input_range.filter(|&n| does_number_satisfy_conditions(n)).collect::<Vec<_>>().len()
}

#[test] fn part_one_ex_1 () { assert_eq!(does_number_satisfy_conditions(111111), true); }
#[test] fn part_one_ex_2 () { assert_eq!(does_number_satisfy_conditions(223450), false); }
#[test] fn part_one_ex_3 () { assert_eq!(does_number_satisfy_conditions(123789), false); }

/// ### Part Two
///
/// [https://adventofcode.com/2019/day/4#part2](https://adventofcode.com/2019/day/4#part2)
///
/// An Elf just remembered one more important detail: the two adjacent matching digits
/// *are not part of a larger group of matching digits*.
///
/// Given this additional criterion, but still ignoring the range rule,
/// the following are now true:
///
///   * `112233` meets these criteria because the digits never decrease
///     and all repeated digits are exactly two digits long.
///   * `123444` no longer meets the criteria
///     (the repeated `44` is part of a larger group of `444`).
///   * `111122` meets the criteria (even though `1` is repeated more than twice,
///     it still contains a double `22`).
///
/// *How many different passwords* within the range given in your puzzle input
/// meet all of the criteria?
#[aoc(day4, part2)]
pub fn solve_part_2 (input_range: &RangeInclusive<u32>) -> usize
{
  let input_range = input_range.clone();
  input_range.filter(|&n| does_number_satisfy_conditions_part_two(n)).collect::<Vec<_>>().len()
}

fn does_number_satisfy_conditions_part_two (n: u32) -> bool
{
  let digits: Vec<_> = (0..6).rev().map(|i| (n / 10_u32.pow(i)) % 10).collect();

  let mut prev_digit = digits[0];
  let mut curr_repeat_count = 1;
  let mut did_any_digits_repeat_only_twice_in_group = false;
  for digit in digits.iter().skip(1)
  {
    //print!("digit: {}, ... ", digit);
    if *digit  < prev_digit { return false; }
    if *digit == prev_digit { curr_repeat_count += 1; }
    else
    {
      if curr_repeat_count == 2
        { did_any_digits_repeat_only_twice_in_group = true; }
      curr_repeat_count = 1;
    }
    //println!("rc: {}, only twice: {}", curr_repeat_count, did_any_digits_repeat_only_twice_in_group);
    prev_digit = *digit;
  }
  if curr_repeat_count == 2 { did_any_digits_repeat_only_twice_in_group = true; }

  did_any_digits_repeat_only_twice_in_group
}

#[test] fn part_two_ex_1 () { assert_eq!(does_number_satisfy_conditions_part_two(112233), true); }
#[test] fn part_two_ex_2 () { assert_eq!(does_number_satisfy_conditions_part_two(123444), false); }
#[test] fn part_two_ex_3 () { assert_eq!(does_number_satisfy_conditions_part_two(111122), true); }
