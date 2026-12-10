use std::{
    collections::{HashSet, VecDeque},
    fmt::Write,
};

use common::{map::Map, prelude::*};

use itertools::Itertools;

register_solver!(Solver);
pub struct Solver;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Path,
    Robot,
    Shelter,
    Crystal,
}

impl std::fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char(match self {
            Cell::Path => '.',
            Cell::Robot => '@',
            Cell::Shelter => 'S',
            Cell::Crystal => '#',
        })
    }
}

impl From<u8> for Cell {
    fn from(value: u8) -> Self {
        match value {
            b'.' => Cell::Path,
            b'@' => Cell::Robot,
            b'S' => Cell::Shelter,
            b'#' => Cell::Crystal,
            _ => unreachable!(),
        }
    }
}

impl DualDaySolver for Solver {
    fn solve_1(&self, input: &str) -> PartResult {
        let result = input
            .split("\n\n")
            .map(|map| Map::parse_bytes(map, Cell::from))
            .map(|map| {
                let robots = map.iter().filter(|(p, c)| **c == Cell::Robot);

                let mut sum = 0;
                for (start, _) in robots {
                    let mut visited = HashSet::new();
                    visited.insert(start);

                    let mut queue = VecDeque::new();
                    queue.push_front((start, 0));
                    let mut cost = 0;
                    while let Some((pos, dist)) = queue.pop_back() {
                        visited.insert(pos);
                        if map[pos] == Cell::Shelter {
                            cost = dist;
                            break;
                        }

                        queue.extend(
                            map.four_adjacent_pos_iter(pos)
                                .filter(|p| {
                                    matches!(map[*p], Cell::Path | Cell::Shelter)
                                        && !visited.contains(p)
                                })
                                .map(|p| (p, dist + 1)),
                        );
                    }

                    sum += cost
                }

                sum
            })
            .product::<i64>();

        PartResult::new(result)
    }
}

const EXAMPLE: &str = include_str!("example.txt");

register_examples!(
    part_1: EXAMPLE => "48384",
    part_2: EXAMPLE => "",
);
