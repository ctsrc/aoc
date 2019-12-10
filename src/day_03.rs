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

//! ## Day 3: Crossed Wires
//!
//! [https://adventofcode.com/2019/day/3](https://adventofcode.com/2019/day/3)
//!
//! The gravity assist was successful, and you're well on your way to the Venus
//! refuelling station. During the rush back on Earth, the fuel management system
//! wasn't completely installed, so that's next on the priority list.
//!
//! Opening the front panel reveals a jumble of wires. Specifically, *two wires* are
//! connected to a central port and extend outward on a grid. You trace the path
//! each wire takes as it leaves the central port, one wire per line of text
//! (your puzzle input).
//!
//! The wires twist and turn, but the two wires occasionally cross paths.
//! To fix the circuit, you need to *find the intersection point closest to
//! the central port*. Because the wires are on a grid, use the
//! [Manhattan distance](https://en.wikipedia.org/wiki/Taxicab_geometry) for this
//! measurement. While the wires do technically cross right at the central port
//! where they both start, this point does not count, nor does a wire count as
//! crossing with itself.
//!
//! For example, if the first wire's path is `R8,U5,L5,D3`, then starting from
//! the central port (`o`), it goes right `8`, up `5`, left `5`, and finally down `3`:
//!
//! ```text
//! ...........
//! ...........
//! ...........
//! ....+----+.
//! ....|....|.
//! ....|....|.
//! ....|....|.
//! .........|.
//! .o-------+.
//! ...........
//! ```
//!
//! Then, if the second wire's path is `U7,R6,D4,L4`, it goes
//! up `7`, right `6`, down `4`, and left `4`:
//!
//! ```text
//! ...........
//! .+-----+...
//! .|.....|...
//! .|..+--X-+.
//! .|..|..|.|.
//! .|.-X--+.|.
//! .|..|....|.
//! .|.......|.
//! .o-------+.
//! ...........
//! ```
//!
//! These wires cross at two locations (marked `X`), but the lower-left one is
//! closer to the central port: its distance is `3 + 3 = 6`.
//!
//! Here are a few more examples:
//!
//!   * ```text
//!     R75,D30,R83,U83,L12,D49,R71,U7,L72
//!     U62,R66,U55,R34,D71,R55,D58,R83
//!     ```
//!     = distance `159`
//!   * ```text
//!     R98,U47,R26,D63,R33,U87,L62,D20,R33,U53,R51
//!     U98,R91,D20,R16,D67,R40,U7,R15,U6,R7
//!     ```
//!     = distance `135`
//!
//! *What is the Manhattan distance* from the central port to the closest intersection?

use aoc_runner_derive::{aoc_generator, aoc};

#[derive(Debug, PartialEq)]
pub enum Orientation
{
  Undefined,
  Vertical,
  Horizontal,
}

#[derive(Debug, PartialEq)]
pub enum Direction
{
  Undefined,
  Up,
  Right,
  Down,
  Left,
}

#[derive(Debug)]
pub struct WireSegment
{
  orientation: Orientation,
  direction: Direction,
  distance_walked: i32,
  x0: i32,
  y0: i32,
  x1: i32,
  y1: i32,
}

impl WireSegment
{
  fn new (orientation: Orientation, direction: Direction, distance_walked: i32, x_prev: i32, y_prev: i32, x_end: i32, y_end: i32) -> Self
  {
    let (x0, x1) = if x_prev <= x_end { (x_prev, x_end) } else { (x_end, x_prev) };
    let (y0, y1) = if y_prev <= y_end { (y_prev, y_end) } else { (y_end, y_prev) };

    Self { orientation, direction, distance_walked, x0, y0, x1, y1, }
  }
}

fn wire_from_single_line_str (single_line: &str) -> Vec<WireSegment>
{
  println!("wfsls");

  let mut wire_segments = vec![];

  let mut x_prev = 0;
  let mut y_prev = 0;
  let mut distance_walked = 0;

  for wire_segment_str in single_line.split(',')
  {
    let mut orientation = Orientation::Undefined;
    let mut direction   = Direction::Undefined;
    let mut x_end = x_prev;
    let mut y_end = y_prev;

    let wire_segment_length = &wire_segment_str[1..].parse::<i32>().unwrap();

    match &wire_segment_str.chars().next().unwrap()
    {
      'U' => { y_end += wire_segment_length; orientation = Orientation::Vertical;   direction = Direction::Up;    },
      'R' => { x_end += wire_segment_length; orientation = Orientation::Horizontal; direction = Direction::Right; },
      'D' => { y_end -= wire_segment_length; orientation = Orientation::Vertical;   direction = Direction::Down;  },
      'L' => { x_end -= wire_segment_length; orientation = Orientation::Horizontal; direction = Direction::Left;  },
      _ => panic!("Bad wire segment format."),
    }

    wire_segments.push(WireSegment::new(orientation, direction, distance_walked, x_prev, y_prev, x_end, y_end));

    x_prev = x_end;
    y_prev = y_end;
    distance_walked += wire_segment_length;
    println!("Distance walked: {}", distance_walked);
  }

  wire_segments
}

#[aoc_generator(day3)]
pub fn input_generator (input: &str) -> (Vec<WireSegment>, Vec<WireSegment>)
{
  let mut str_lines = input.lines();

  let wire1 = wire_from_single_line_str(str_lines.next().unwrap());
  let wire2 = wire_from_single_line_str(str_lines.next().unwrap());

  //println!("{:?}", wire1);
  //println!("{:?}", wire2);

  (wire1, wire2)
}

struct WireSegmentIntersection<'a>
{
  index: (usize, usize),
  wires_a: Vec<&'a WireSegment>,
  wires_b: Vec<&'a WireSegment>,
}

impl<'a> WireSegmentIntersection<'a>
{
  fn new (wires_a: &'a Vec<WireSegment>, wires_b: &'a Vec<WireSegment>) -> Self
  {
    println!("wsi");

    let wires_a = wires_a.iter().filter(|wire| wire.orientation == Orientation::Horizontal).collect();
    let wires_b = wires_b.iter().filter(|wire| wire.orientation == Orientation::Vertical).collect();

    Self { index: (0, 0), wires_a, wires_b, }
  }
}

impl<'a> Iterator for WireSegmentIntersection<'a>
{
  type Item = (&'a WireSegment, &'a WireSegment);

  fn next (&mut self) -> Option<Self::Item>
  {
    //println!("next {:?}", self.index);

    while self.index.0 < self.wires_a.len()
    {
      //println!("dot zero {}", self.index.0);
      let horizontal_wire = &self.wires_a[self.index.0];

      while self.index.1 < self.wires_b.len()
      {
        //println!("dot one {}", self.index.1);
        let vertical_wire = &self.wires_b[self.index.1];
        self.index.1 += 1;

        if horizontal_wire.x0 < vertical_wire.x0 && horizontal_wire.x1 > vertical_wire.x1
          && vertical_wire.y0 < horizontal_wire.y0 && vertical_wire.y1 > horizontal_wire.y1
        {
          return Some((horizontal_wire, vertical_wire));
        }
      }

      self.index.1 = 0;
      self.index.0 += 1;
    }

    None
  }
}

fn min_manhattan_distance_intersection (wires_a: &Vec<WireSegment>, wires_b: &Vec<WireSegment>) -> u16
{
  let mut min_manhattan_distance = std::u16::MAX;

  let wire_segment_intersection = WireSegmentIntersection::new(wires_a, wires_b);
  for (horizontal_wire, vertical_wire) in wire_segment_intersection
  {
    //println!("{:?} {:?}", horizontal_wire, vertical_wire);

    let x_distance = if vertical_wire.x0 >= 0   { vertical_wire.x0 }   else { -vertical_wire.x0 };
    let y_distance = if horizontal_wire.y0 >= 0 { horizontal_wire.y0 } else { -horizontal_wire.y0 };

    let manhattan_distance = (x_distance + y_distance) as u16;

    if manhattan_distance < min_manhattan_distance
    {
      min_manhattan_distance = manhattan_distance;
    }
  }

  min_manhattan_distance
}

#[aoc(day3, part1)]
pub fn solve_part_1 (input_wires: &(Vec<WireSegment>, Vec<WireSegment>)) -> u16
{
  std::cmp::min(min_manhattan_distance_intersection(&input_wires.0, &input_wires.1),
            min_manhattan_distance_intersection(&input_wires.1, &input_wires.0))
}

const EX1INPUT: &str =
  "R8,U5,L5,D3\n\
   U7,R6,D4,L4";
#[test] fn part_one_ex_1 () { assert_eq!(solve_part_1(&mut input_generator(EX1INPUT)), 6); }

const EX2INPUT: &str =
  "R75,D30,R83,U83,L12,D49,R71,U7,L72\n\
   U62,R66,U55,R34,D71,R55,D58,R83";
#[test] fn part_one_ex_2 () { assert_eq!(solve_part_1(&mut input_generator(EX2INPUT)), 159); }

const EX3INPUT: &str =
  "R98,U47,R26,D63,R33,U87,L62,D20,R33,U53,R51\n\
   U98,R91,D20,R16,D67,R40,U7,R15,U6,R7";
#[test] fn part_one_ex_3 () { assert_eq!(solve_part_1(&mut input_generator(EX3INPUT)), 135); }

/// ### Part Two
///
/// [https://adventofcode.com/2019/day/3#part2](https://adventofcode.com/2019/day/3#part2)
///
/// It turns out that this circuit is very timing-sensitive; you actually need to
/// *minimize the signal delay*.
///
/// To do this, calculate the *number of steps* each wire takes to reach each intersection;
/// choose the intersection where the *sum of both wires' steps* is lowest. If a wire visits
/// a position on the grid multiple times, use the steps value from the *first* time it visits
/// that position when calculating the total value of a specific intersection.
///
/// The number of steps a wire takes is the total number of grid squares the wire has entered
/// to get to that location, including the intersection being considered. Again consider
/// the example from above:
///
/// ```text
/// ...........
/// .+-----+...
/// .|.....|...
/// .|..+--X-+.
/// .|..|..|.|.
/// .|.-X--+.|.
/// .|..|....|.
/// .|.......|.
/// .o-------+.
/// ...........
/// ```
///
/// In the above example, the intersection closest to the central port is reached after
/// `8+5+5+2 = 20` steps by the first wire and `7+6+4+3 = 20` steps by the second wire
/// for a total of `20+20 = 40` steps.
///
/// However, the top-right intersection is better: the first wire takes only `8+5+2 = 15`
/// and the second wire takes only `7+6+2 = 15`, a total of `15+15 = 30` steps.
///
/// Here are the best steps for the extra examples from above:
///
///   * ```text
///     R75,D30,R83,U83,L12,D49,R71,U7,L72
///     U62,R66,U55,R34,D71,R55,D58,R83
///     ```
///     = `610` steps
///   * ```text
///     R98,U47,R26,D63,R33,U87,L62,D20,R33,U53,R51
///     U98,R91,D20,R16,D67,R40,U7,R15,U6,R7
///     ```
///     = `410` steps
///
/// *What is the fewest combined steps the wires must take to reach an intersection?*
#[aoc(day3, part2)]
pub fn solve_part_2 (input_wires: &(Vec<WireSegment>, Vec<WireSegment>)) -> u32
{
  std::cmp::min(min_walking_distance_intersection(&input_wires.0, &input_wires.1),
                min_walking_distance_intersection(&input_wires.1, &input_wires.0))
}

fn min_walking_distance_intersection (wires_a: &Vec<WireSegment>, wires_b: &Vec<WireSegment>) -> u32
{
  let mut min_walking_distance = std::u32::MAX;

  let wire_segment_intersection = WireSegmentIntersection::new(wires_a, wires_b);
  for (horizontal_wire, vertical_wire) in wire_segment_intersection
  {
    let horizontal_walking_distance_remaining =
      if horizontal_wire.direction == Direction::Right { vertical_wire.x0   - horizontal_wire.x0 }
      else                                             { horizontal_wire.x1 - vertical_wire.x0   };

    let vertical_walking_distance_remaining =
      if vertical_wire.direction == Direction::Up { horizontal_wire.y0 - vertical_wire.y0   }
      else                                        { vertical_wire.y1   - horizontal_wire.y0 };

    let walking_distance =
      (horizontal_wire.distance_walked + vertical_wire.distance_walked +
        horizontal_walking_distance_remaining + vertical_walking_distance_remaining) as u32;

    if walking_distance < min_walking_distance
    {
      println!("h: {:?}", horizontal_wire);
      println!("v: {:?}", vertical_wire);
      min_walking_distance = walking_distance;
    }
  }

  min_walking_distance
}

#[test] fn part_two_ex_1 () { assert_eq!(solve_part_2(&mut input_generator(EX1INPUT)), 30); }
#[test] fn part_two_ex_2 () { assert_eq!(solve_part_2(&mut input_generator(EX2INPUT)), 610); }
#[test] fn part_two_ex_3 () { assert_eq!(solve_part_2(&mut input_generator(EX3INPUT)), 410); }
