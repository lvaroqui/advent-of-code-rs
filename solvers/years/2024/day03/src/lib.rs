use common::prelude::*;

use regex::Regex;

register_solver!(Solver);
pub struct Solver;

impl DualDaySolver for Solver {
    fn solve_1(&self, input: &str) -> PartResult {
        let mul_parser = MulParser::new();

        let mut res = 0;
        for i in 0..input.len() {
            let slice = &input[i..];
            if let Some((a, b)) = mul_parser.parse(slice) {
                res += a * b;
            }
        }

        PartResult::new(res)
    }

    fn solve_2(&self, input: &str) -> PartResult {
        let mul_parser = MulParser::new();

        let mut enabled = true;
        let mut res = 0;
        for i in 0..input.len() {
            let slice = &input[i..];
            if slice.starts_with("don't()") {
                enabled = false
            } else if slice.starts_with("do()") {
                enabled = true;
            } else if enabled {
                if let Some((a, b)) = mul_parser.parse(slice) {
                    res += a * b;
                }
            }
        }

        PartResult::new(res)
    }
}

struct MulParser(Regex);

impl MulParser {
    fn new() -> Self {
        Self(Regex::new(r"^mul\(([0-9]+),([0-9]+)\)").unwrap())
    }

    fn parse(&self, input: &str) -> Option<(i32, i32)> {
        let captures = self.0.captures(input);
        captures.map(|c| (c[1].parse().unwrap(), c[2].parse().unwrap()))
    }
}

const EXAMPLE_1: &str = indoc! {"
    xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))
"};

const EXAMPLE_2: &str = indoc! {"
    xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))
"};

register_examples!(
    part_1: EXAMPLE_1 => 161,
    part_2: EXAMPLE_2 => 48,
);
