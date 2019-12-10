use aoc_runner_derive::aoc_lib;

pub mod day_01;
pub mod day_02;
pub mod day_03;
pub mod day_04;
//pub mod day_05;
//pub mod day_06;
//pub mod day_07;
//pub mod day_08;
//pub mod day_09;
//pub mod day_10;
//pub mod day_11;
//pub mod day_12;
//pub mod day_13;
//pub mod day_14;
//pub mod day_15;
//pub mod day_16;
//pub mod day_17;
//pub mod day_18;
//pub mod day_19;
//pub mod day_20;
//pub mod day_21;
//pub mod day_22;
//pub mod day_23;
//pub mod day_24;
//pub mod day_25;

aoc_lib!{ year = 2019 }

macro_rules! day_xx_solutions_correct { ($name: ident, $input_fname_wo_ext: expr, $daym: ident, $pt1_ans: expr, $pt2_ans: expr) => {
  #[test] fn $name ()
  {
    let input = include_str!(concat!("../input/2019/", $input_fname_wo_ext, ".txt")).trim_end_matches('\n');
    assert_eq!($daym::solve_part_1(&$daym::input_generator(input)), $pt1_ans);
    assert_eq!($daym::solve_part_2(&$daym::input_generator(input)), $pt2_ans);
  }
}}

day_xx_solutions_correct!(day_01_solutions_correct,  "day1", day_01, 3403509, 5102369);
day_xx_solutions_correct!(day_02_solutions_correct,  "day2", day_02, 3760627,    7195);
day_xx_solutions_correct!(day_03_solutions_correct,  "day3", day_03,    1064,   25676);
day_xx_solutions_correct!(day_04_solutions_correct,  "day4", day_04,    1099,     710);
/*
day_xx_solutions_correct!(day_05_solutions_correct,  "day5", day_05, (), ());
day_xx_solutions_correct!(day_06_solutions_correct,  "day6", day_06, (), ());
day_xx_solutions_correct!(day_07_solutions_correct,  "day7", day_07, (), ());
day_xx_solutions_correct!(day_08_solutions_correct,  "day8", day_08, (), ());
day_xx_solutions_correct!(day_09_solutions_correct,  "day9", day_09, (), ());
day_xx_solutions_correct!(day_10_solutions_correct, "day10", day_10, (), ());
day_xx_solutions_correct!(day_11_solutions_correct, "day11", day_11, (), ());
day_xx_solutions_correct!(day_12_solutions_correct, "day12", day_12, (), ());
day_xx_solutions_correct!(day_13_solutions_correct, "day13", day_13, (), ());
day_xx_solutions_correct!(day_14_solutions_correct, "day14", day_14, (), ());
day_xx_solutions_correct!(day_15_solutions_correct, "day15", day_15, (), ());
day_xx_solutions_correct!(day_16_solutions_correct, "day16", day_16, (), ());
day_xx_solutions_correct!(day_17_solutions_correct, "day17", day_17, (), ());
day_xx_solutions_correct!(day_18_solutions_correct, "day18", day_18, (), ());
day_xx_solutions_correct!(day_19_solutions_correct, "day19", day_19, (), ());
day_xx_solutions_correct!(day_20_solutions_correct, "day20", day_20, (), ());
day_xx_solutions_correct!(day_21_solutions_correct, "day21", day_21, (), ());
day_xx_solutions_correct!(day_22_solutions_correct, "day22", day_22, (), ());
day_xx_solutions_correct!(day_23_solutions_correct, "day23", day_23, (), ());
day_xx_solutions_correct!(day_24_solutions_correct, "day24", day_24, (), ());
day_xx_solutions_correct!(day_25_solutions_correct, "day25", day_25, (), ());
*/
