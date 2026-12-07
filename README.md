# Advent of Code - Rust

My solutions to (some) days of [Advent of Code](https://adventofcode.com/) in [Rust](https://www.rust-lang.org) 🦀.

# Framework

This repository provides facilities to make *Advent of Code* more enjoyable:
 - Automatically generate the boilerplate for a new day 🖊️
 - Automatically download inputs 🌐
 - Run one or more solutions, with builtin time measurements ⌚
 - Solution labeling to provide multiple versions for the same day 🏷️
 - Check solutions against the puzzle examples ⚗️

# How to use ?


## Prerequisites

Inputs are automatically downloaded from *AoC* website, you should provide your session key in a [solvers/session-key](./solvers/session-key) file.

## Running solutions

The wrapper script [cargo.sh](./cargo.sh) ensures the glue code is generated. You should use it instead of directly calling `cargo`.

The solutions are run by the [cli](./solvers/cli/), here are a few example like so:

```bash
# Run day 2 of 2024
./cargo.sh run -- --year 2024 --day 2

# Run day 7 of 2024 labelled 'iterative'
./cargo.sh run --release -- -y 2024 -d 7 -l iterative

# Run all solutions from year 2024
./cargo.sh run --release -- -y 2024 -l all

# Run all solutions
./cargo.sh run --release -- -y 2024
```

## Solvers and examples

A day is a crate named `year<year>_day<day>` (e.g. `year2024_day07`), in [solvers/years](./solvers/years/). Its solvers and its puzzle examples register themselves for the year and day of the crate name:

```rust
register_solver!(Solver);
register_solver!(SolverIterativeBruteForce, "iterative");

const EXAMPLE: &str = indoc! {"
    3   4
    4   3
"};

register_examples!(
    part_1: EXAMPLE => 11,
    part_2: include_str!("../example_2.txt") => "4,6,3",
);
```

- Write small examples inline with `indoc!`, which removes the indentation.
- Put big examples (more than 20 lines) in a file next to `Cargo.toml`.
- A part can have several examples: repeat `part_1:`.
- The examples apply to every solver of the day, labeled or not.

Use `-t` to check the solvers against the examples instead of solving the real input. It works with the other flags:

```bash
# Check all solvers of day 7 of 2024
./cargo.sh run --release -- -y 2024 -d 7 -l all -t

# Check all days of 2024
./cargo.sh run --release -- -y 2024 -t
```

The command fails if an example fails.

# TODOs

- Check solution against AoC automatically(with cache to avoid spamming the site)?
- Import [2021](https://github.com/lvaroqui/advent-of-code-2021-rust) and remove repo from github