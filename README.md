# Advent of Code Solutions

[![Crates.io](https://img.shields.io/crates/v/codetrotter_aoc_solutions.svg)](https://crates.io/crates/codetrotter_aoc_solutions)

My solutions for [Advent of Code](https://adventofcode.com/).

You'll need the Rust toolchain to build from source – get it from
the official site at https://rustup.rs.

I am currently using Rust stable version 1.100.1
(cargo 1.100.1 (3acc79c0c 2026-11-05) + rustc 1.100.1 (20ddd0171 2026-11-25)).

See also: [AoC Puzzle Description HTML `<article>` Fragment to Markdown Converter](https://github.com/ctsrc/puzzle-desc-md).

## Solving a new puzzle

Download new inputs:

```
# Save a new token and download everything
cargo run --bin aoc-dl -- --session <TOKEN> -a
```

Initialize Rust file for AoC puzzle solution:

```zsh
cargo run --bin init-day --release -- year day
```

For example, for AoC 2026 day 6:

```zsh
cargo run --bin init-day --release -- 2026 6
```

After that, grab the `<article>` element for that puzzle day + part 1,
and use the [`aoc-html-fragments`](https://github.com/ctsrc/aoc-html-fragments)
program (separate repo) to generate Markdown doc-comments, and insert those
into the Rust file.

Then solve it :)

## Solved puzzles

### 2026

| Day | Puzzle name                     | Part 1 in Rust         | Part 2 in Rust         |
|-----|---------------------------------|------------------------|------------------------|
|   1 | [Dusty Shed][2026D01]           | [Solved][2026D01P1] ⭐ | [Solved][2026D01P2] ⭐ |
|   2 | [Fulminating Farmland][2026D02] | [Solved][2026D02P1] ⭐ | [Solved][2026D02P2] ⭐ |
|   3 | [Foggy Forest][2026D03]         | [Solved][2026D03P1] ⭐ | [Solved][2026D03P2] ⭐ |
|   4 | [Perilous Pier][2026D04]        | [Solved][2026D04P1] ⭐ | [Solved][2026D04P2] ⭐ |
|   5 | [Rhythmic Factory][2026D05]     | [Solved][2026D05P1] ⭐ | [Solved][2026D05P2] ⭐ |

### 2019

| Day | Puzzle name                                   | Part 1 in Rust         | Part 2 in Rust         | Part 1 in Intcode | Part 2 in Intcode |
|-----|-----------------------------------------------|------------------------|------------------------|-------------------|-------------------|
|   1 | [The Tyranny of the Rocket Equation][2019D01] | [Solved][2019D01P1] ⭐️ | [Solved][2019D01P2] ⭐️ | Pending           | Pending           |
|   2 | [1202 Program Alarm][2019D02]                 | [Solved][2019D02P1] ⭐️ | [Solved][2019D02P2] ⭐️ | Pending           | Pending           |
|   3 | [Crossed Wires][2019D03]                      | [Solved][2019D03P1] ⭐️ | [Solved][2019D03P2] ⭐️ | Pending           | Pending           |
|   4 | [Secure Container][2019D04]                   | [Solved][2019D04P1] ⭐️ | [Solved][2019D04P2] ⭐️ | Pending           | Pending           |
|   5 | [Sunny with a Chance of Asteroids][2019D05]   | [Solved][2019D05P1] ⭐️ | [Solved][2019D05P2] ⭐️ | Pending           | Pending           |
|   6 | [Universal Orbit Map][2019D06]                | [Solved][2019D06P1] ⭐️ | [Solved][2019D06P2] ⭐️ | Pending           | Pending           |
|   7 | [Amplification Circuit][2019D07]              | [Solved][2019D07P1] ⭐️ | [Solved][2019D07P2] ⭐️ | Pending           | Pending           |
|   8 | [Space Image Format][2019D08]                 | [Solved][2019D08P1] ⭐️ | [Solved][2019D08P2] ⭐️ | Pending           | Pending           |
|   9 | [Sensor Boost][2019D09]                       | [Solved][2019D09P1] ⭐️ | [Solved][2019D09P2] ⭐️ | Pending           | Pending           |
|  10 | | Pending | Pending | Pending | Pending |
|  11 | | Pending | Pending | Pending | Pending |
|  12 | | Pending | Pending | Pending | Pending |
|  13 | | Pending | Pending | Pending | Pending |
|  14 | | Pending | Pending | Pending | Pending |
|  15 | | Pending | Pending | Pending | Pending |
|  16 | | Pending | Pending | Pending | Pending |
|  17 | | Pending | Pending | Pending | Pending |
|  18 | | Pending | Pending | Pending | Pending |
|  19 | | Pending | Pending | Pending | Pending |
|  20 | | Pending | Pending | Pending | Pending |
|  21 | | Pending | Pending | Pending | Pending |
|  22 | | Pending | Pending | Pending | Pending |
|  23 | | Pending | Pending | Pending | Pending |
|  24 | | Pending | Pending | Pending | Pending |
|  25 | | Pending | Pending | Pending | Pending |

## Docs

```bash
RUSTDOCFLAGS=(
  --html-before-content docs_additions/header.html
  --html-in-header docs_additions/style.html
  --default-theme dark
)
RUSTDOCFLAGS="${RUSTDOCFLAGS[*]}" \
  cargo doc \
    --lib \
    --no-deps \
    --release \
    --target-dir ../aoc-docs/ \
    --open
```

https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/

## Running tests

```bash
cargo test --release
```

## Clippy lints

```bash
cargo clippy --all-targets --all-features --release -- -Dwarnings
```

## Usage

### Most recent day available of latest year available

```zsh
cargo run --release
```

### Last implemented day of a given year

Example: Year 2019.

```zsh
cargo run --release -- -y 2019
```

### Specific days and parts

Example: Year 2019 day 3 (both parts), and day 5 part 2.

```zsh
cargo run --release -- -y 2019 3 5.2
```

### Running solutions for all solved days with both parts

Every implemented solution, all years.

```bash
cargo run --release -- -a
```

Example: Every implemented solution for year 2026.

```bash
cargo run --release -- -a -y 2026
```

## `aoc-dl` usage

A puzzle input download utility called `aoc-dl` is included in this repo.

### Preparation: Retrieve session cookie from web browser

Log in to [adventofcode.com](https://adventofcode.com) in your browser,
then copy the value of the `session` cookie. It's a long hex string,
and it's the same credential the site uses to keep you logged in.

#### Finding the cookie token

- **Chrome, Edge, or Brave:** Press `Cmd+Option+I` to open DevTools, then go to **Application → Storage → Cookies → https://adventofcode.com**. Select the row named `session` and copy its **Value**.
- **Firefox:** Press `Cmd+Option+I`, open the **Storage** tab, then expand **Cookies → https://adventofcode.com**. Copy the **Value** of `session`.
- **Safari:** Enable the Develop menu in Settings → Advanced. Then choose **Develop → Show Web Inspector**, open the **Storage** tab, and copy the `session` value under **Cookies → adventofcode.com**.

### Saving the cookie token

When `aoc-dl` is provided with the AoC cookie token, the token is saved for later runs.
On macOS, `dirs` puts it under `~/Library/Application Support/aoc-fetch/session`, not `~/.config`,
so you can check that path to confirm it was stored.

Treat the session cookie like a password. Anyone who has it can act as your logged-in account,
so don't commit it to git or paste it into shared places. If you log out of Advent of Code
or the cookie expires, copy a new one and run with `--session` again.

#### Save session cookie token and exit

Run the tool once, providing the token as argument:

```zsh
cargo run --bin aoc-dl -- --session TOKEN
```

#### Save a new token and download everything

```zsh
cargo run --bin aoc-dl -- --session <TOKEN> -a
```

### Download a single puzzle using previously saved token

Example:

```zsh
cargo run --bin aoc-dl -- --year 2023 --day 7
```

[2019D01]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_01/
[2019D02]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_02/
[2019D03]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_03/
[2019D04]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_04/
[2019D05]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_05/
[2019D06]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_06/
[2019D07]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_07/
[2019D08]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_08/
[2019D09]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_09/

[2019D01P1]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_01/fn.solve_part_1.html
[2019D01P2]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_01/fn.solve_part_2.html
[2019D02P1]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_02/fn.solve_part_1.html
[2019D02P2]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_02/fn.solve_part_2.html
[2019D03P1]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_03/fn.solve_part_1.html
[2019D03P2]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_03/fn.solve_part_2.html
[2019D04P1]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_04/fn.solve_part_1.html
[2019D04P2]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_04/fn.solve_part_2.html
[2019D05P1]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_05/fn.solve_part_1.html
[2019D05P2]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_05/fn.solve_part_2.html
[2019D06P1]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_06/fn.solve_part_1.html
[2019D06P2]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_06/fn.solve_part_2.html
[2019D07P1]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_07/fn.solve_part_1.html
[2019D07P2]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_07/fn.solve_part_2.html
[2019D08P1]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_08/fn.solve_part_1.html
[2019D08P2]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_08/fn.solve_part_2.html
[2019D09P1]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_09/fn.solve_part_1.html
[2019D09P2]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2019/day_09/fn.solve_part_2.html

[2026D01]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_01/
[2026D02]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_02/
[2026D03]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_03/
[2026D04]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_04/
[2026D05]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_05/

[2026D01P1]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_01/fn.solve_part_1.html
[2026D01P2]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_01/fn.solve_part_2.html
[2026D02P1]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_02/fn.solve_part_1.html
[2026D02P2]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_02/fn.solve_part_2.html
[2026D03P1]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_03/fn.solve_part_1.html
[2026D03P2]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_03/fn.solve_part_2.html
[2026D04P1]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_04/fn.solve_part_1.html
[2026D04P2]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_04/fn.solve_part_2.html
[2026D05P1]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_05/fn.solve_part_1.html
[2026D05P2]: https://ctsrc.github.io/aoc/doc/codetrotter_aoc_solutions/aoc_2026/day_05/fn.solve_part_2.html
