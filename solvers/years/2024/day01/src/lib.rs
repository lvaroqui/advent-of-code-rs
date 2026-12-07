use common::prelude::*;

register_solver!(Solver);

pub struct Solver;

impl MonoDaySolver for Solver {
    fn solve(&self, input: &str) -> (PartResult, PartResult) {
        let (mut list_a, mut list_b): (Vec<_>, Vec<_>) = input
            .lines()
            .map(|l| {
                let mut line = l.split_whitespace();
                (
                    line.next().unwrap().parse::<i32>().unwrap(),
                    line.next().unwrap().parse::<i32>().unwrap(),
                )
            })
            .unzip();

        list_a.sort();
        list_b.sort();

        let res1 = list_a
            .iter()
            .zip(list_b.iter())
            .map(|(a, b)| (a - b).abs())
            .sum::<i32>();

        let res2 = list_a
            .iter()
            .map(|a| a * list_b.iter().filter(|b| **b == *a).count() as i32)
            .sum::<i32>();

        (PartResult::new(res1), PartResult::new(res2))
    }
}

const EXAMPLE: &str = indoc! {"
    3   4
    4   3
    2   5
    1   3
    3   9
    3   3
"};

register_examples!(
    part_1: EXAMPLE => 11,
    part_2: EXAMPLE => 31,
);
