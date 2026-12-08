use common::prelude::*;

use chumsky::prelude::*;

register_solver!(Solver);
pub struct Solver;

#[derive(Debug)]
struct Input {
    seed: String,
    password_start: usize,
    password_length: usize,
}

impl DualDaySolver for Solver {
    fn solve_1(&self, input: &str) -> PartResult {
        solve(input, 0)
    }

    fn solve_2(&self, input: &str) -> PartResult {
        solve(input, 100000000000000)
    }
}

fn solve(input: &str, offset: usize) -> PartResult {
    let input = parser().parse(input).unwrap();
    let seed = input.seed.as_bytes();

    let start_index = input.password_start + offset - 1;

    let mut res = Vec::with_capacity(input.password_length);

    for i in start_index..start_index + input.password_length {
        res.push(solve_letter(seed, i));
    }

    PartResult::new(str::from_utf8(&res).unwrap())
}

fn solve_letter(seed: &[u8], index: usize) -> u8 {
    if index < seed.len() {
        return seed[index];
    }

    let batch = get_current_batch(index, seed.len());
    let offset_in_batch = index - ((batch * (batch + 1)) / 2 + seed.len());

    let source_index = 2 * batch - offset_in_batch;

    solve_letter(seed, source_index)
}

fn get_current_batch(index: usize, seed_length: usize) -> usize {
    debug_assert!(seed_length <= index);

    let pos = (index - seed_length) as f64;

    let discriminant = 0.25 + 2.0 * pos as f64;

    (discriminant.sqrt() - 0.5).max(0.0) as usize
}

fn parser() -> impl Parser<char, Input, Error = Simple<char>> {
    let number = text::int(10).map(|i: String| i.parse::<usize>().unwrap());

    let seed = just("Seed: ").ignore_then(text::ident()).padded();
    let password_start = just("Password start: ").ignore_then(number).padded();
    let password_length = just("Password length: ").ignore_then(number).padded();

    seed.then(password_start).then(password_length).map(
        |((seed, password_start), password_length)| Input {
            seed,
            password_start,
            password_length,
        },
    )
}

const EXAMPLE: &str = indoc! {"
    Seed: abcde
    Password start: 60
    Password length: 8
"};

register_examples!(
    part_1: EXAMPLE => "dceacbed",
    part_2: EXAMPLE => "edebcaac",
);
