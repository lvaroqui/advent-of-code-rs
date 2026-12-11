use std::{collections::VecDeque, fmt::Write};

use common::{
    map::{Map, Vec2},
    prelude::*,
};

use hashbrown::{DefaultHashBuilder, HashMap, HashSet};

use itertools::Itertools;
use priority_queue::PriorityQueue;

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
                map.iter()
                    .filter(|(_, c)| **c == Cell::Robot)
                    .map(|(start, _)| {
                        let mut visited = HashSet::new();

                        let mut queue = VecDeque::new();
                        queue.push_back((start, 0));
                        while let Some((pos, dist)) = queue.pop_front() {
                            visited.insert(pos);
                            if map[pos] == Cell::Shelter {
                                return dist;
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

                        unreachable!()
                    })
                    .sum::<i64>()
            })
            .product::<i64>();

        PartResult::new(result)
    }

    fn solve_2(&self, input: &str) -> PartResult {
        let result = input
            .split("\n\n")
            .map(|map| Map::parse_bytes(map, Cell::from))
            .map(|map| {
                let robots_pos = map
                    .iter()
                    .filter_map(|(p, c)| (*c == Cell::Robot).then_some(p))
                    .collect_vec();
                let mut visited = HashSet::new();

                let costs = compute_costs(&map);

                let mut queue = PriorityQueue::<_, _, DefaultHashBuilder>::with_default_hasher();
                queue.push((robots_pos, 0), 0);

                while let Some(((robots_pos, dist), _prio)) = queue.pop() {
                    if robots_pos.iter().all(|pos| map[*pos] == Cell::Shelter) {
                        return dist;
                    }

                    visited.insert(robots_pos.clone());

                    let next_robots_pos = [Vec2::NORTH, Vec2::EAST, Vec2::SOUTH, Vec2::WEST]
                        .iter()
                        .filter_map(|direction| {
                            let new_robots_pos = robots_pos
                                .iter()
                                .map(|pos| {
                                    let new_pos = *pos + *direction;
                                    if !matches!(map[new_pos], Cell::Crystal) {
                                        new_pos
                                    } else {
                                        *pos
                                    }
                                })
                                .collect_vec();

                            if visited.contains(&new_robots_pos) {
                                return None;
                            }

                            let heuristic = (dist as i32)
                                + new_robots_pos.iter().map(|p| costs[p]).max().unwrap();

                            Some(((new_robots_pos, dist + 1), -heuristic))
                        });

                    queue.extend(next_robots_pos);
                }

                unreachable!()
            })
            .product::<i64>();

        PartResult::new(result)
    }
}

fn compute_costs(map: &Map<Cell>) -> HashMap<Vec2, i32> {
    let mut costs = HashMap::new();

    let mut queue: VecDeque<_> = map
        .iter()
        .filter(|(_, c)| **c == Cell::Shelter)
        .map(|(p, _)| (p, 0))
        .collect();

    while let Some((pos, dist)) = queue.pop_front() {
        costs.insert(pos, dist);

        queue.extend(
            map.four_adjacent_pos_iter(pos)
                .filter(|p| !matches!(map[*p], Cell::Crystal) && !costs.contains_key(p))
                .map(|p| (p, dist + 1)),
        );
    }

    costs
}

const EXAMPLE: &str = include_str!("example.txt");

register_examples!(
    part_1: EXAMPLE => "48384",
    part_2: EXAMPLE => "11424",
);
