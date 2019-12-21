//! ## Advent of Code 2019 Solutions
//!
//! My solutions for [Advent of Code 2019](https://adventofcode.com/2019/).
//!
//! Source on GitHub: [https://github.com/ctsrc/aoc-2019](https://github.com/ctsrc/aoc-2019)

pub const AOC_SOLUTION_PRINTERS: &[fn(Part)] =
  &[
    day_01::print_solution,
    day_02::print_solution,
    day_03::print_solution,
    day_04::print_solution,
  ];

macro_rules! solution_printer {
  ($day_n: expr, $printer_name: ident, $input_generator: ident, $input: ident, $solver_part_1: ident, $solver_part_2: ident) =>
  {
    pub fn $printer_name (part: crate::Part)
    {
      if part == crate::Part::Both
      {
        $printer_name(crate::Part::One);
        $printer_name(crate::Part::Two);
        return;
      }

      print!("Day {}, part {}", $day_n, part);

      let t0 = std::time::Instant::now();
      let mut input = $input_generator($input);
      let t1 = std::time::Instant::now();
      let solution: String =
      {
        if part == crate::Part::One
        {
          format!("{}", $solver_part_1(&mut input))
        }
        else {
          format!("{}", $solver_part_2(&mut input))
        }
      };
      let t2 = std::time::Instant::now();

      println!();
      println!("  - Input generator: {:?}", t1 - t0);
      println!("  - Solver: {:?}", t2 - t1);
      println!("  - Solution: {}", solution);
    }
  };
}

pub mod day_01;
pub mod day_02;
pub mod day_03;
pub mod day_04;
/*
pub mod day_05;
pub mod day_06;
pub mod day_07;
pub mod day_08;
pub mod day_09;
pub mod day_10;
pub mod day_11;
pub mod day_12;
pub mod day_13;
pub mod day_14;
pub mod day_15;
pub mod day_16;
pub mod day_17;
pub mod day_18;
pub mod day_19;
pub mod day_20;
pub mod day_21;
pub mod day_22;
pub mod day_23;
pub mod day_24;
pub mod day_25;
*/

#[derive(PartialEq)]
pub enum Part
{
  One,
  Two,
  Both,
}

impl std::fmt::Display for Part
{
  fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error>
  {
    if *self == Part::One
    {
      f.write_fmt(format_args!("{}", 1))?;
    }
    else if *self == Part::Two
    {
      f.write_fmt(format_args!("{}", 2))?;
    }
    Ok(())
  }
}
