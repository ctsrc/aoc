/*
 * Copyright (c) 2019, 2020 Erik Nordstrøm <erik@nordstroem.no>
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

use std::sync::mpsc::{Sender, Receiver};
use std::sync::mpsc;
use std::thread;
use std::thread::JoinHandle;

solution_printer!(9, print_solution, input_generator, INPUT, solve_part_1, solve_part_2);

pub const INPUT: &str = include_str!("../input/2019/day9.txt");

/// ### Day 9: Sensor Boost
///
/// [https://adventofcode.com/2019/day/9](https://adventofcode.com/2019/day/9)
///
/// You've just said goodbye to the rebooted rover and left Mars when you
/// receive a faint distress signal coming from the asteroid belt.  It must be
/// the Ceres monitoring station!
///
/// In order to lock on to the signal, you'll need to boost your sensors. The
/// Elves send up the latest *BOOST* program - Basic Operation Of System Test.
///
/// While BOOST (your puzzle input) is capable of boosting your sensors, for
/// tenuous safety reasons, it refuses to do so until the computer it runs on
/// passes some checks to demonstrate it is a *complete Intcode computer*.
///
/// [Your existing Intcode computer](https://adventofcode.com/2019/day/5) is missing one key feature: it needs support
/// for parameters in *relative mode*.
///
/// Parameters in mode `2`, *relative mode*, behave very similarly to parameters in
/// *position mode*: the parameter is interpreted as a position.  Like position
/// mode, parameters in relative mode can be read from or written to.
///
/// The important difference is that relative mode parameters don't count from
/// address `0`.  Instead, they count from a value called the *relative base*. The
/// *relative base* starts at `0`.
///
/// The address a relative mode parameter refers to is itself *plus* the current
/// *relative base*. When the relative base is `0`, relative mode parameters and
/// position mode parameters with the same value refer to the same address.
///
/// For example, given a relative base of `50`, a relative mode parameter of `-7`
/// refers to memory address `50 + -7 = 43`.
///
/// The relative base is modified with the *relative base offset* instruction:
///
///   - Opcode `9` *adjusts the relative base* by the value of its only parameter.
///     The relative base increases (or decreases, if the value is negative)
///     by the value of the parameter.
///
/// For example, if the relative base is `2000`, then after the instruction
/// `109,19`, the relative base would be `2019`. If the next instruction were
/// `204,-34`, then the value at address `1985` would be output.
///
/// Your Intcode computer will also need a few other capabilities:
///
///   - The computer's available memory should be much larger than the initial
///     program. Memory beyond the initial program starts with the value `0` and
///     can be read or written like any other memory. (It is invalid to try to
///     access memory at a negative address, though.)
///   - The computer should have support for large numbers. Some instructions
///     near the beginning of the BOOST program will verify this capability.
///
/// Here are some example programs that use these features:
///
///   - `109,1,204,-1,1001,100,1,100,1008,100,16,101,1006,101,0,99` takes no
///     input and produces a [copy of itself](https://en.wikipedia.org/wiki/Quine_(computing)) as output.
///   - `1102,34915192,34915192,7,4,7,99,0` should output a 16-digit number.
///   - `104,1125899906842624,99` should output the large number in the middle.
///
/// The BOOST program will ask for a single input; run it in test mode by
/// providing it the value `1`. It will perform a series of checks on each
/// opcode, output any opcodes (and the associated parameter modes) that seem
/// to be functioning incorrectly, and finally output a BOOST keycode.
///
/// Once your Intcode computer is fully functional, the BOOST program should
/// report no malfunctioning opcodes when run in test mode; it should only
/// output a single value, the BOOST keycode. *What BOOST keycode does it
/// produce?*
///
/// ### Examples
///
/// ```
/// use codetrotter_aoc_2019_solutions::day_09::{input_generator, run_single_program_with_predefined_inputs};
/// const EX1PROG: &'static str = "109,1,204,-1,1001,100,1,100,1008,100,16,101,1006,101,0,99";
/// assert_eq!(run_single_program_with_predefined_inputs(&input_generator(EX1PROG), &[]),
///   vec![109,1,204,-1,1001,100,1,100,1008,100,16,101,1006,101,0,99]);
/// ```
///
/// ```
/// # use codetrotter_aoc_2019_solutions::day_09::{input_generator, run_single_program_with_predefined_inputs};
/// const EX2PROG: &'static str = "1102,34915192,34915192,7,4,7,99,0";
/// let number_str = run_single_program_with_predefined_inputs(&input_generator(EX2PROG), &[])[0].to_string();
/// assert_eq!(number_str.len(), 16);
/// ```
///
/// ```
/// # use codetrotter_aoc_2019_solutions::day_09::{input_generator, run_single_program_with_predefined_inputs};
/// const EX3PROG: &'static str = "104,1125899906842624,99";
/// assert_eq!(run_single_program_with_predefined_inputs(&input_generator(EX3PROG), &[]),
///   vec![1125899906842624]);
/// ```
///
/// ### Solution
///
/// ⚠️ SPOILER ALERT ⚠️
///
/// ```
/// use codetrotter_aoc_2019_solutions::day_09::{INPUT, input_generator, solve_part_1};
/// assert_eq!(solve_part_1(&mut input_generator(INPUT)), panic!("Not yet solved"));
/// ```
pub fn solve_part_1 (input_memory: &Memory) -> Intcode
{
  unimplemented!()
}

pub type Intcode = i64;
pub type Memory = Vec<Intcode>;
pub type InputsPortA = [Intcode];
pub type OutputsPortB = Vec<Intcode>;

pub fn input_generator (input: &str) -> Memory
{
  input.trim_end_matches('\n').split(',').map(|intcode_str| intcode_str.parse::<Intcode>().unwrap()).collect()
}

enum Instruction
{
  Add,
  Multiply,
  ReadFromPortA,
  WriteToPortB,
  JumpIfTrue,
  JumpIfFalse,
  LessThan,
  Equals,
  Exit,
}

pub fn run_single_program_with_predefined_inputs (memory: &Memory, inputs: &InputsPortA) -> OutputsPortB
{
  let (emulator_input_tx,  emulator_input_rx)  = mpsc::channel();
  let (emulator_output_tx, emulator_output_rx) = mpsc::channel();
  let (output_reader_signal_tx, output_reader_signal_rx) = mpsc::channel();

  debug_log!("Start output reader");
  let output_reader_handle = thread::spawn(move ||
  {
    debug_log!("Output reader started");
    let mut outputs = vec![];
    loop
    {
      match emulator_output_rx.try_recv()
      {
        Ok(value) =>
        {
          debug_log!(format_args!("Output reader read {}", value));
          outputs.push(value);
        },
        Err(_) => match output_reader_signal_rx.try_recv()
        {
          Ok(_)  => break,
          Err(_) => (),
        }
      }
    }
    debug_log!("Output reader shutting down");
    outputs
  });

  debug_log!("Start Intcode computer emulator");
  let emulator_handle =
    run_intcode_computer_emulator_thread(memory.clone(), emulator_input_rx,  emulator_output_tx);

  // TODO: Input writer

  debug_log!("Join threads");

  emulator_handle.join().unwrap();

  output_reader_signal_tx.send(true);

  let outputs = output_reader_handle.join().unwrap();

  outputs
}

pub struct EmulationFinished
{
  pub memory: Memory,
  pub pc: usize,
  pub num_inputs_read: u64,
  pub num_outputs_written: u64,
}

pub fn run_intcode_computer_emulator_thread (mut memory: Memory, inputs_port_a_rx: Receiver<Intcode>, outputs_port_b_tx: Sender<Intcode>) -> JoinHandle<EmulationFinished>
{
  thread::spawn(move ||
  {
    debug_log!("Intcode computer emulator started");

    let mut pc = 0;
    let mut num_inputs_read = 0;
    let mut num_outputs_written = 0;

    loop
    {
      let opcode = memory[pc];

      let (instruction, input_param_values_in_mem, output_param_value_in_mem) = match opcode % 100
      {
         1 => (Instruction::Add,           &memory[pc+1..=pc+2], Some(memory[pc+3])),
         2 => (Instruction::Multiply,      &memory[pc+1..=pc+2], Some(memory[pc+3])),
         3 => (Instruction::ReadFromPortA, &[][..],              Some(memory[pc+1])),
         4 => (Instruction::WriteToPortB,  &memory[pc+1..=pc+1], None),
         5 => (Instruction::JumpIfTrue,    &memory[pc+1..=pc+2], None),
         6 => (Instruction::JumpIfFalse,   &memory[pc+1..=pc+2], None),
         7 => (Instruction::LessThan,      &memory[pc+1..=pc+2], Some(memory[pc+3])),
         8 => (Instruction::Equals,        &memory[pc+1..=pc+2], Some(memory[pc+3])),
        99 => (Instruction::Exit,          &[][..],              None),
         _ => panic!("Invalid opcode {} at position {}", opcode, pc),
      };

      let mut input_param_modes = opcode / 100;
      let mut input_param_values = Vec::from(input_param_values_in_mem);
      for input_param_value in input_param_values.iter_mut()
      {
        if input_param_modes & 1 == 0 // position mode
          { *input_param_value = memory[*input_param_value as usize]; }
        input_param_modes /= 10;
      }
      assert_eq!(input_param_modes, 0);

      pc += input_param_values.len() + output_param_value_in_mem.is_some() as usize + 1;

      match instruction
      {
        Instruction::Add           => memory[output_param_value_in_mem.unwrap() as usize] = input_param_values[0] + input_param_values[1],
        Instruction::Multiply      => memory[output_param_value_in_mem.unwrap() as usize] = input_param_values[0] * input_param_values[1],
        Instruction::ReadFromPortA => { memory[output_param_value_in_mem.unwrap() as usize] = inputs_port_a_rx.recv().unwrap(); num_inputs_read += 1; },
        Instruction::WriteToPortB  => { outputs_port_b_tx.send(input_param_values[0]).unwrap(); num_outputs_written += 1; },
        Instruction::JumpIfTrue    => if input_param_values[0] != 0 { pc = input_param_values[1] as usize; },
        Instruction::JumpIfFalse   => if input_param_values[0] == 0 { pc = input_param_values[1] as usize; },
        Instruction::LessThan      => memory[output_param_value_in_mem.unwrap() as usize] = (input_param_values[0]  < input_param_values[1]) as Intcode,
        Instruction::Equals        => memory[output_param_value_in_mem.unwrap() as usize] = (input_param_values[0] == input_param_values[1]) as Intcode,
        Instruction::Exit          => break,
      }
    }

    EmulationFinished
    {
      memory,
      pc,
      num_inputs_read,
      num_outputs_written,
    }
  })
}

/// ### Day 9, Part Two
///
/// [https://adventofcode.com/2019/day/9#part2](https://adventofcode.com/2019/day/9#part2)
///
/// ### Solution
///
/// ⚠️ SPOILER ALERT ⚠️
///
/// ```
/// use codetrotter_aoc_2019_solutions::day_09::{INPUT, input_generator, solve_part_2};
/// assert_eq!(solve_part_2(&input_generator(INPUT)), panic!("Not yet solved"));
/// ```
pub fn solve_part_2 (input_memory: &Memory) -> Intcode
{
  unimplemented!()
}
