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

//! ### Day 5: Rhythmic Factory
//!
//! You exit the mountain pass and turn the corner to arrive at some kind of
//! large manufacturing facility. Although the facility produces a vast assortment
//! of useful components, what you're here for today is multiple large tanks
//! of *magic smoke*.
//!
//! The Elves don't need any help loading the
//! [magic smoke](https://en.wikipedia.org/wiki/Magic_smoke) onto the train,
//! so you spend a few minutes exploring the interesting machines in the facility.
//! In one room, a group of Elves is struggling to operate what appears to be a normal
//! [microwave](https://en.wikipedia.org/wiki/Microwave_oven).
//!
//! As you approach, you discover that the Elves are just trying to figure out how to
//! input the appropriate cook time for their lunch. Once you're close enough
//! to read the button labels, you immediately realize the problem:
//! this isn't actually a normal microwave at all. It's a *fancy microwave*.
//!
//! Fancy microwaves are similar to normal microwaves. They have a screen
//! which can display digits, and they have buttons that let you input
//! the cook time. However, one important difference is that fancy microwaves
//! have *unusual buttons* (for optimized product experience ergonomics, apparently).

/// The screen initially displays the value `0`. The available buttons (your puzzle input)
/// might be any of the following, where `A` and `B` are placeholders for numbers:
///
///   - `[A]`: When pressed, appends `A` to the displayed value.
///     (If the displayed value was `0`, it is replaced with `A` instead.)
///     So, if the screen currently shows `0`, pushing `[3]` once
///     would change the value to `3`, and pushing it a second time
///     would change the value to `33`.
///   - `[*A]`: When pressed, multiplies the displayed value by `A`.
///     If the screen currently shows `0`, pushing `[*11]` once would leave
///     the value as `0`; if the screen currently shows `123`, pushing `[*11]`
///     would change the value to `1353`.
///   - `[/A]`: When pressed, divides the displayed value by `A`, rounded down.
///     If the screen currently shows `118`, pushing `[/7]` would change
///     the value to `16`; pushing `[/7]` again would change the value to `2`.
///   - `[A->B]`: When pressed, replaces all instances of `A`
///     in the displayed value with `B`. If the screen currently shows `101`,
///     pushing `[1->8]` would change the value to `808`. If the screen currently
///     shows `0`, pushing `[0->8]` would change the value to `8`.
///   - `[oct]`: When pressed, replaces the displayed value with the digits
///     of its [octal](https://en.wikipedia.org/wiki/Octal) representation.
///     If the screen currently shows `123`, pushing `[oct]` would change
///     the value to `173`; pushing `[oct]` a second time would change
///     the value to `255`.
///   - `[bksp]`: When pressed, removes the rightmost digit of the displayed value.
///     (If the displayed value only had one digit, the value becomes `0` instead.)
///     If the screen currently shows `26`, pushing `[bksp]` would change the value to `2`;
///     pushing `[bksp]` a second time would change the value to `0`, and pushing
///     `[bksp]` again would leave the value as `0`.
pub const INPUT: &str = include_str!("../../input/2026/day05.txt");

use std::collections::HashSet;
use std::iter::repeat_n;
use std::num::{NonZeroU64, ParseIntError};
use std::str::FromStr;

use itertools::Itertools;
use thiserror::Error;

solution_printer!(
    5,
    print_solution,
    input_generator,
    INPUT,
    solve_part_1,
    solve_part_2
);

/// ### Part One
///
/// Rather than call you every time they want to cook something in the microwave,
/// the Elves would like to know
/// *every number that they can reach with at most three button presses*
/// (starting from the screen displaying `0`).
///
/// For example, suppose the fancy microwave had these buttons:
///
/// ```text
/// [9] [*9] [/2] [1->9] [oct] [bksp]
/// ```
///
/// Starting from `0`, you could obtain the following numbers with
/// *at most three button presses* (where each number is followed by
/// an example method to obtain it):
///
/// ```text
/// 0: (no buttons pushed)
/// 1: [9][oct][bksp]
/// 2: [9][/2][/2]
/// 4: [9][/2]
/// 5: [9][oct][/2]
/// 8: [9][*9][bksp]
/// 9: [9]
/// 11: [9][oct]
/// 13: [9][oct][oct]
/// 36: [9][/2][*9]
/// 40: [9][*9][/2]
/// 49: [9][9][/2]
/// 81: [9][*9]
/// 89: [9][*9][1->9]
/// 99: [9][9]
/// 119: [9][oct][9]
/// 121: [9][*9][oct]
/// 143: [9][9][oct]
/// 729: [9][*9][*9]
/// 819: [9][*9][9]
/// 891: [9][9][*9]
/// 999: [9][9][9]
/// ```
///
/// The sum of all of these numbers (counting each distinct number only once) is `4268`.
///
/// Considering just the buttons on the Elves' fancy microwave,
/// *what is the sum of every number reachable in at most three button presses?*
///
/// ### Example inputs, and their corresponding expected outputs, as doctests
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_05::{input_generator, solve_part_1};
/// let example_input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
/// assert_eq!(solve_part_1(&mut input_generator(example_input)), 4268);
/// ```
///
/// ### Solution for given input file
///
/// (Input varies for different AoC users. This one is for the input file for my user.)
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_05::{INPUT, input_generator, solve_part_1};
/// assert_eq!(solve_part_1(&mut input_generator(INPUT)), 21013);
/// ```
pub fn solve_part_1<T>(input_buttons: &mut T) -> u64
where
    T: Iterator<Item = Button> + Clone,
{
    let mut reachable_numbers = HashSet::new();
    // As per puzzle text, the initial starting value of 0 with no button pushes counts.
    // Although not strictly necessary to include in terms of the final answer that sums
    // up all the numbers we can arrive at, since adding 0 to that or not gives the same answer.
    reachable_numbers.insert(0);

    // Single button presses are straight forward. Start with 0 each time and press a single button.
    for single_button in input_buttons.clone() {
        let displayed_value = single_button.press(0);
        reachable_numbers.insert(displayed_value);
    }

    // I debated whether I should manually implement combinatorics, or use itertools for it.
    // I have decided that I consider it ok to rely on itertools in my AoC solutions.
    // In the case of permutations, I have previously implemented similar things
    // by hand in another language in a different situation anyway. In production code I would
    // use itertools too. (But of course there are many libraries I would use in prod that I
    // intentionally avoid in AoC and instead implement puzzle solutions by hand.)

    // Permutations of two button presses, including using the same button twice.
    let permutations_2 = input_buttons
        .clone()
        .flat_map(|n| repeat_n(n, 2).take(2))
        .permutations(2);
    // Permutations of two button presses, including using the same button three times.
    let permutations_3 = input_buttons
        .flat_map(|n| repeat_n(n, 3).take(3))
        .permutations(3);

    for button_combo in permutations_2.chain(permutations_3) {
        eprintln!("{:?}", button_combo);
        let mut displayed_value = 0;
        for button in button_combo {
            displayed_value = button.press(displayed_value);
        }
        reachable_numbers.insert(displayed_value);
    }

    reachable_numbers.into_iter().sum()
}

pub type DisplayValue = u64;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Button {
    Append(u64),
    Multiply(u64),
    Divide(NonZeroU64),
    Replace(u64, u64),
    Octalize,
    RemoveRightmostDigit,
}

#[derive(Debug, Error)]
pub enum ParseButtonError {
    #[error("expected a button wrapped in '[' and ']', got {0:?}")]
    MissingBrackets(String),

    #[error("unknown button: {0}")]
    UnknownButton(String),

    #[error("invalid number: {input:?}")]
    InvalidNumber {
        input: String,
        source: ParseIntError,
    },

    #[error("cannot divide by zero")]
    DivideByZero,
}

fn parse_number(s: &str) -> Result<u64, ParseButtonError> {
    s.parse().map_err(|source| ParseButtonError::InvalidNumber {
        input: s.to_owned(),
        source,
    })
}

impl FromStr for Button {
    type Err = ParseButtonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .strip_circumfix('[', ']')
            .ok_or_else(|| ParseButtonError::MissingBrackets(s.to_owned()))?;

        match inner {
            "oct" => Ok(Self::Octalize),
            "bksp" => Ok(Self::RemoveRightmostDigit),
            _ if let Some(n) = inner.strip_prefix('/') => {
                let divisor = parse_number(n)?;
                let divisor = NonZeroU64::new(divisor).ok_or(ParseButtonError::DivideByZero)?;
                Ok(Self::Divide(divisor))
            }
            _ if let Some(n) = inner.strip_prefix('*') => Ok(Self::Multiply(parse_number(n)?)),
            _ if inner.chars().all(|c| c.is_ascii_digit()) => {
                Ok(Self::Append(parse_number(inner)?))
            }
            _ => match inner.split_once("->") {
                Some((from, to)) => Ok(Self::Replace(parse_number(from)?, parse_number(to)?)),
                None => Err(ParseButtonError::UnknownButton(inner.to_owned())),
            },
        }
    }
}

impl Button {
    pub fn press(self, display_value: DisplayValue) -> DisplayValue {
        match self {
            Button::Append(a) => {
                if a > 9 {
                    // For now, we only care to handle appending of digits 0 to 9, not bigger numbers.
                    panic!("Out of bounds: {a}");
                }
                display_value * 10 + a
            }
            Button::Multiply(m) => display_value * m,
            Button::Divide(d) => display_value / d,
            Button::Replace(a, b) => {
                if a > 9 || b > 9 {
                    // For now, we only care to handle replacing of digits 0 to 9, not bigger numbers.
                    panic!("Out of bounds: {a}, {b}");
                }

                let mut display_value_remain = display_value;
                let mut digit_n = 0;
                let mut result = 0;
                'replace_digits: loop {
                    let cur_digit = display_value_remain % 10;
                    display_value_remain /= 10;

                    if cur_digit == a {
                        result += b * 10_u64.pow(digit_n);
                    } else {
                        result += cur_digit * 10_u64.pow(digit_n);
                    }

                    digit_n += 1;

                    if display_value_remain == 0 {
                        // Finished looping over all digits of the number
                        break 'replace_digits;
                    }
                }

                result
            }
            Button::Octalize => {
                // > each digit in octal can be written as a unique three-digit binary number
                // <https://www.wikihow.com/Convert-from-Decimal-to-Octal>

                // 0 = 0b000
                // 1 = 0b001
                // 2 = 0b010
                // 3 = 0b011
                // 4 = 0b100
                // 5 = 0b101
                // 6 = 0b110
                // 7 = 0b111

                // 123 = 0o173 = 0b001111011
                //       ^       ^
                //       |       `- From the above quote about writing an octal digit in binary.
                //       |
                //       `- From the provided example in the puzzle stating 123 in base 10 is octal 173.

                let mut display_value_remain = display_value;
                let mut octal_digit_n = 0;
                let mut result = 0;
                'read_octal_digits: loop {
                    let octal_digit = display_value_remain & 0b111;
                    display_value_remain >>= 3;

                    //eprintln!("{display_value_remain} {octal_digit} {octal_digit_n}");

                    result += octal_digit * 10_u64.pow(octal_digit_n);

                    octal_digit_n += 1;

                    if display_value_remain == 0 {
                        // Finished looping over all digits of the number
                        break 'read_octal_digits;
                    }
                }

                result
            }
            Button::RemoveRightmostDigit => display_value / 10,
        }
    }
}

/// Convert input string to typed data.
pub fn input_generator(input_buttons: &'static str) -> impl Iterator<Item = Button> + Clone {
    input_buttons
        .split_whitespace()
        .map(|s| Button::from_str(s).expect("Invalid button"))
}

/// ### Part Two
///
/// Sometimes, when their code is [compiling](https://xkcd.com/303/),
/// the Elves have time for *more* than three button presses.
/// They'd like to know *every* number they can make using the buttons on the fancy microwave.
///
/// Of course, even fancy microwaves have limits, regardless of what the fancy salespeople
/// want you to believe. In this case, the fancy microwave's screen can only display
/// *at most four digits*. As a safety feature, if a button would cause the value displayed
/// by the screen to exceed four digits, that button instead *does nothing*.
///
/// So, if the displayed value were `4096`, pushing `[*2]`would change the value
/// to `8192`. However, pushing `[*2]` while the screen shows `8192` would have no effect,
/// leaving the displayed value as `8192`.
///
/// Consider the above example again. Starting from `0`, you could obtain many different
/// numbers with *any number of button presses*. The sum of every distinct number
/// you could obtain is `35332647`.
///
/// *What is the sum of every number reachable in any number of button presses?*
///
/// ### Example inputs, and their corresponding expected outputs, as doctests
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_05::{input_generator, solve_part_2};
/// let example_input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
/// assert_eq!(solve_part_2(&mut input_generator(example_input)), 35332647);
/// ```
///
/// ### Solution for given input file
///
/// (Input varies for different AoC users. This one is for the input file for my user.)
///
/// ```
/// # use codetrotter_aoc_solutions::aoc_2026::day_05::{INPUT, input_generator, solve_part_2};
/// //assert_eq!(solve_part_2(&mut input_generator(INPUT)), unimplemented!());
/// ```
pub fn solve_part_2<T>(input_buttons: &mut T) -> u64
where
    T: Iterator<Item = Button>,
{
    let input_buttons: Vec<_> = input_buttons.collect();

    let mut reachable_numbers = HashSet::new();
    // As per puzzle text, the initial starting value of 0 with no button pushes counts.
    // Although not strictly necessary to include in terms of the final answer that sums
    // up all the numbers we can arrive at, since adding 0 to that or not gives the same answer.
    reachable_numbers.insert(0);

    eprintln!("{input_buttons:?}");
    press_buttons(&input_buttons, &mut reachable_numbers, 0);

    reachable_numbers.into_iter().sum()
}

pub fn press_buttons(
    buttons: &[Button],
    reachable_numbers: &mut HashSet<DisplayValue>,
    display_value: DisplayValue,
) {
    for button in buttons {
        let display_value_new = button.press(display_value);
        //eprintln!("{display_value}, {button:?}, {display_value_new}");

        if display_value_new > 9999 {
            // Puzzle text said microwave display can show four digits at most,
            // and that any operation resulting in more digits than that is a no-op.
            continue;
        }

        if reachable_numbers.contains(&display_value_new) {
            // If we've already seen this display value it will be a waste of time
            // to continue recursing on that prefix, since we are then repeating
            // exploration that we already finished.
            continue;
        } else {
            reachable_numbers.insert(display_value_new);
            press_buttons(buttons, reachable_numbers, display_value_new);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZero;
    use test_case::test_case;

    use super::{Button, DisplayValue, input_generator};

    #[test]
    fn parse_valid_buttons_string() {
        let example_input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let expected_output_buttons = [
            Button::Append(9),
            Button::Multiply(9),
            Button::Divide(NonZero::new(2).unwrap()),
            Button::Replace(1, 9),
            Button::Octalize,
            Button::RemoveRightmostDigit,
        ]
        .into_iter();
        let output_buttons = input_generator(example_input);
        assert!(expected_output_buttons.eq(output_buttons));
    }

    #[test_case(Button::Append(3), 0, 3)]
    #[test_case(Button::Append(3), 3, 33)]
    #[test_case(Button::Multiply(11), 0, 0)]
    #[test_case(Button::Multiply(11), 123, 1353)]
    #[test_case(Button::Divide(NonZero::new(7).unwrap()), 118, 16)]
    #[test_case(Button::Divide(NonZero::new(7).unwrap()), 16, 2)]
    #[test_case(Button::Replace(1, 8), 101, 808)]
    #[test_case(Button::Replace(0, 8), 0, 8)]
    #[test_case(Button::Octalize, 123, 173)]
    #[test_case(Button::Octalize, 173, 255)]
    #[test_case(Button::RemoveRightmostDigit, 26, 2)]
    #[test_case(Button::RemoveRightmostDigit, 2, 0)]
    #[test_case(Button::RemoveRightmostDigit, 0, 0)]
    fn press_button(button: Button, display_value: DisplayValue, expected: DisplayValue) {
        assert_eq!(button.press(display_value), expected);
    }
}
