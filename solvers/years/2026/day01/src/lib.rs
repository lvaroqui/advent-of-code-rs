use std::collections::HashMap;

use common::prelude::*;

use itertools::Itertools;

register_solver!(Solver);
pub struct Solver;

impl MonoDaySolver for Solver {
    fn solve(&self, input: &str) -> (PartResult, PartResult) {
        let mut bins = HashMap::new();
        for n in input.lines().map(|l| l.parse::<u32>().unwrap()) {
            *bins.entry(n).or_insert(0) += 1;
        }

        let sorted = bins
            .iter()
            .sorted_by_key(|(_num, count)| *count)
            .map(|(k, _v)| *k)
            .collect_vec();

        (
            PartResult::new(sorted.iter().rev().take(3).product::<u32>()),
            PartResult::new(sorted.iter().take(3).product::<u32>()),
        )
    }
}

const EXAMPLE: &str = include_str!("../example.txt");

register_examples!(
    part_1: EXAMPLE => 186276,
    part_2: EXAMPLE => 193050,
);
