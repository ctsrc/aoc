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

use clap::crate_version;
use clap::load_yaml;
use clap::App;

use codetrotter_aoc_2019_solutions::{Part, AOC_SOLUTION_PRINTERS};

fn main() -> std::io::Result<()> {
    let yaml = load_yaml!("aoc-2019-cli.yaml");
    let args = App::from_yaml(yaml).version(crate_version!()).get_matches();

    if let Some(days_sub) = args.subcommand_matches("days") {
        let days = days_sub.values_of("day").unwrap();
        for day_str in days {
            let mut day_str_split = day_str.split('.');
            let day: usize = day_str_split.next().unwrap().parse().unwrap();
            let part = match day_str_split.next() {
                Some(part_num_str) => Part::from(part_num_str),
                None => Part::Both,
            };

            if day <= AOC_SOLUTION_PRINTERS.len() {
                AOC_SOLUTION_PRINTERS[(day - 1) as usize](part)?;
            } else {
                panic!("Day {} - Not implemented!", day);
            }
        }
    } else if args.is_present("run_all") {
        for print_solution_day_n in AOC_SOLUTION_PRINTERS {
            print_solution_day_n(Part::Both)?;
        }
    } else {
        AOC_SOLUTION_PRINTERS[AOC_SOLUTION_PRINTERS.len() - 1](Part::Both)?;
    }

    Ok(())
}
