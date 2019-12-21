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

use std::time::Instant;

use clap::load_yaml;
use clap::crate_version;
use clap::App;

use aoc_2019::*;

#[derive(PartialEq)]
enum Part
{
  One,
  Two,
  Both,
}

const AOC_SOLUTION_PRINTERS: &[fn(Part)] = &[print_solution_day_1];

fn main ()
{
  let yaml = load_yaml!("cli.yaml");
  let args = App::from_yaml(yaml).version(crate_version!()).get_matches();

  if let Some(days_sub) = args.subcommand_matches("days")
  {
    let days = days_sub.values_of("day").unwrap();
    for day in days
    {
      println!("{}", day);
    }
  }
  else if args.is_present("all")
  {
    for print_solution_day_n in AOC_SOLUTION_PRINTERS
    {
      print_solution_day_n(Part::Both);
    }
  }
  else
  {
    AOC_SOLUTION_PRINTERS[AOC_SOLUTION_PRINTERS.len() - 1](Part::Both);
  }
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

fn print_solution_day_1 (part: Part)
{
  if part == Part::Both
  {
    print_solution_day_1(Part::One);
    print_solution_day_1(Part::Two);
    return;
  }

  print!("Day 1, part {}", part);

  let t0 = Instant::now();
  let mut input = day_01::input_generator(day_01::INPUT);
  let t1 = Instant::now();
  let solution =
  {
    if part == Part::One
    {
      day_01::solve_part_1(&mut input)
    }
    else {
      day_01::solve_part_2(&mut input)
    }
  };
  let t2 = Instant::now();

  println!();
  println!("  - Input generator: {:?}", t1 - t0);
  println!("  - Solver: {:?}", t2 - t1);
  println!("  - Solution: {}", solution);
}
