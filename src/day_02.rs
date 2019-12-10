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

//! ## Day 2: 1202 Program Alarm
//!
//! [https://adventofcode.com/2019/day/2](https://adventofcode.com/2019/day/2)
//!
//! On the way to your [gravity assist](https://en.wikipedia.org/wiki/Gravity_assist)
//! around the Moon, your ship computer beeps angrily about a
//! "[1202 program alarm](https://www.hq.nasa.gov/alsj/a11/a11.landing.html#1023832)".
//! On the radio, an Elf is already explaining how to handle the situation:
//! "Don't worry, that's perfectly norma--" The ship computer
//! [bursts into flames](https://en.wikipedia.org/wiki/Halt_and_Catch_Fire).
//!
//! You notify the Elves that the computer's
//! [magic smoke](https://en.wikipedia.org/wiki/Magic_smoke) seems to have escaped.
//! "That computer ran *Intcode* programs like the gravity assist program it was working on;
//! surely there are enough spare parts up there to build a new Intcode computer!"
//!
//! An Intcode program is a list of [integers](https://en.wikipedia.org/wiki/Integer)
//! separated by commas (like `1,0,0,3,99`). To run one, start by looking at the first integer
//! (called position `0`). Here, you will find an *opcode* - either `1`, `2`, or `99`.
//! The opcode indicates what to do; for example, `99` means that the program is finished
//! and should immediately halt. Encountering an unknown opcode means something went wrong.
//!
//! Opcode `1` *adds* together numbers read from two positions and stores the result
//! in a third position. The three integers *immediately after* the opcode tell you
//! these three positions - the first two indicate the *positions* from which you should
//! read the input values, and the third indicates the *position* at which the output
//! should be stored.
//!
//! For example, if your Intcode computer encounters `1,10,20,30`, it should
//! read the values at positions `10` and `20`, add those values, and then
//! overwrite the value at position `30` with their sum.
//!
//! Opcode `2` works exactly like opcode `1`, except it *multiplies* the two inputs
//! instead of adding them. Again, the three integers after the opcode indicate
//! *where* the inputs and outputs are, not their values.
//!
//! Once you're done processing an opcode, *move to the next one*
//! by stepping forward `4` positions.
//!
//! For example, suppose you have the following program:
//!
//! ```text
//! 1,9,10,3,2,3,11,0,99,30,40,50
//! ```
//!
//! For the purposes of illustration, here is the same program split into multiple lines:
//!
//! ```text
//! 1,9,10,3,
//! 2,3,11,0,
//! 99,
//! 30,40,50
//! ```
//!
//! The first four integers, `1,9,10,3`, are at positions `0`, `1`, `2`, and `3`.
//! Together, they represent the first opcode (`1`, addition), the positions of the two
//! inputs (`9` and `10`), and the position of the output (`3`). To handle this opcode,
//! you first need to get the values at the input positions: position `9` contains `30`,
//! and position `10` contains `40`. *Add* these numbers together to get `70`. Then, store
//! this value at the output position; here, the output position (`3`) is at position `3`,
//! so it overwrites itself. Afterward, the program looks like this:
//!
//! ```text
//! 1,9,10,70,
//! 2,3,11,0,
//! 99,
//! 30,40,50
//! ```
//!
//! Step forward `4` positions to reach the next opcode, `2`. This opcode works just like
//! the previous, but it multiplies instead of adding. The inputs are at positions `3`
//! and `11`; these positions contain `70` and `50` respectively. Multiplying these produces
//! `3500`; this is stored at position `0`:
//!
//! ```text
//! 3500,9,10,70,
//! 2,3,11,0,
//! 99,
//! 30,40,50
//! ```
//!
//! Stepping forward `4` more positions arrives at opcode `99`, halting the program.
//!
//! Here are the initial and final states of a few more small programs:
//!
//!   * `1,0,0,0,99` becomes `2,0,0,0,99` (`1 + 1 = 2`).
//!   * `2,3,0,3,99` becomes `2,3,0,6,99` (`3 * 2 = 6`).
//!   * `2,4,4,5,99,0` becomes `2,4,4,5,99,9801` (`99 * 99 = 9801`).
//!   * `1,1,1,4,99,5,6,0,99` becomes `30,1,1,4,2,5,6,0,99`.
//!
//! Once you have a working computer, the first step is to restore the gravity assist program
//! (your puzzle input) to the "1202 program alarm" state it had just before the last computer
//! caught fire. To do this, *before running the program*, replace position `1` with the value
//! `12` and replace position `2` with the value `2`. *What value is left at position `0`*
//! after the program halts?

use aoc_runner_derive::{aoc_generator, aoc};

type Intcode = usize;

#[aoc_generator(day2)]
pub fn input_generator (input: &str) -> Vec<Intcode>
{
  input.split(',').map(|intcode_str| intcode_str.parse::<Intcode>().unwrap()).collect()
}

pub fn run_intcode_program (program: &mut Vec<Intcode>) -> &Vec<Intcode>
{
  let mut pc = 0;

  loop
  {
    let opcode = program[pc];

    if opcode == 1 || opcode == 2
    {
      let target_pos = program[pc + 3];

      program[target_pos] =
        if opcode == 1
        {
          program[program[pc + 1]] + program[program[pc + 2]]
        }
        else
        {
          program[program[pc + 1]] * program[program[pc + 2]]
        };
    }
    else if opcode == 99
    {
      break;
    }
    else
    {
      panic!("Invalid opcode {} at position {}", opcode, pc);
    }

    pc += 4;
  }
  program
}

#[aoc(day2, part1)]
pub fn solve_part_1 (input_program: &Vec<Intcode>) -> Intcode
{
  let mut program = input_program.clone();
  program[1] = 12;
  program[2] = 2;
  run_intcode_program(&mut program)[0]
}

#[test] fn part_one_ex_1 () { assert_eq!(run_intcode_program(&mut input_generator("1,0,0,0,99")),           &[2,0,0,0,99]); }
#[test] fn part_one_ex_2 () { assert_eq!(run_intcode_program(&mut input_generator("2,3,0,3,99")),           &[2,3,0,6,99]); }
#[test] fn part_one_ex_3 () { assert_eq!(run_intcode_program(&mut input_generator("2,4,4,5,99,0")),         &[2,4,4,5,99,9801]); }
#[test] fn part_one_ex_4 () { assert_eq!(run_intcode_program(&mut input_generator("1,1,1,4,99,5,6,0,99") ), &[30,1,1,4,2,5,6,0,99]); }

/*
/// ### Part Two
///
/// [https://adventofcode.com/2019/day/2#part2](https://adventofcode.com/2019/day/2#part2)
///
#[aoc(day2, part2)]
pub fn solve_part_2 (input_masses: &Vec<Mass>) -> ()
{
  unimplemented!();
}

#[test] fn part_two_ex_1 () { assert_eq!(solve_part_2(&input_generator("")), []); }
#[test] fn part_two_ex_2 () { assert_eq!(solve_part_2(&input_generator("")), []); }
#[test] fn part_two_ex_3 () { assert_eq!(solve_part_2(&input_generator("")), []); }
*/
