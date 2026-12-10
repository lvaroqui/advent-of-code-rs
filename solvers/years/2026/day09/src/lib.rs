use std::collections::HashSet;

use common::{
    map::{Map, Vec2},
    prelude::*,
};
use itertools::Itertools;

register_solver!(Solver);
pub struct Solver;

#[derive(Debug, Clone, Copy)]
enum Cell {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BR,
    BL,
    AR,
    AL,
}

impl Cell {
    fn goes_to(self, dir: Vec2) -> Option<bool> {
        match self {
            Cell::Obstruction => Some(false),
            Cell::Damaged => None,
            Cell::Vertical if dir == Vec2::NORTH || dir == Vec2::SOUTH => Some(true),
            Cell::Horizontal if dir == Vec2::EAST || dir == Vec2::WEST => Some(true),
            Cell::BR if dir == Vec2::SOUTH || dir == Vec2::EAST => Some(true),
            Cell::BL if dir == Vec2::SOUTH || dir == Vec2::WEST => Some(true),
            Cell::AR if dir == Vec2::NORTH || dir == Vec2::EAST => Some(true),
            Cell::AL if dir == Vec2::NORTH || dir == Vec2::WEST => Some(true),
            _ => Some(false),
        }
    }

    fn cost(self) -> i64 {
        match self {
            Cell::Obstruction => 0,
            Cell::Damaged => 0,
            Cell::Vertical => 2,
            Cell::Horizontal => 3,
            Cell::BR => 5,
            Cell::BL => 7,
            Cell::AR => 11,
            Cell::AL => 13,
        }
    }

    fn traces() -> &'static [Cell] {
        &[
            Cell::Vertical,
            Cell::Horizontal,
            Cell::BR,
            Cell::BL,
            Cell::AR,
            Cell::AL,
        ]
    }

    fn could_fit(&self, adjacent: [Option<bool>; 4]) -> bool {
        const T: Option<bool> = Some(true);
        const F: Option<bool> = Some(false);
        match (self, adjacent) {
            (Cell::Obstruction, _) | (Cell::Damaged, _) => unreachable!(),
            (Cell::Vertical, [F, _, _, _] | [_, _, F, _] | [_, T, _, _] | [_, _, _, T])
            | (Cell::Horizontal, [_, F, _, _] | [_, _, _, F] | [T, _, _, _] | [_, _, T, _])
            | (Cell::BR, [_, _, F, _] | [_, F, _, _] | [T, _, _, _] | [_, _, _, T])
            | (Cell::BL, [_, _, F, _] | [_, _, _, F] | [T, _, _, _] | [_, T, _, _])
            | (Cell::AR, [F, _, _, _] | [_, F, _, _] | [_, _, T, _] | [_, _, _, T])
            | (Cell::AL, [F, _, _, _] | [_, _, _, F] | [_, _, T, _] | [_, T, _, _]) => false,
            _ => true,
        }
    }
}

impl From<u8> for Cell {
    fn from(value: u8) -> Self {
        match value {
            b'#' => Cell::Obstruction,
            b'.' => Cell::Damaged,
            b'|' => Cell::Vertical,
            b'-' => Cell::Horizontal,
            b'F' => Cell::BR,
            b'7' => Cell::BL,
            b'L' => Cell::AR,
            b'J' => Cell::AL,
            _ => unreachable!(),
        }
    }
}

impl std::fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Cell::Obstruction => "#",
                Cell::Damaged => ".",
                Cell::Vertical => "│",
                Cell::Horizontal => "─",
                Cell::BR => "┌",
                Cell::BL => "┐",
                Cell::AR => "└",
                Cell::AL => "┘",
            }
        )
    }
}

impl DualDaySolver for Solver {
    fn solve_1(&self, input: &str) -> PartResult {
        let mut map = Map::parse_bytes(input, Cell::from);

        solve_trivial_damaged_cells(&mut map);

        PartResult::new(compute_cost(&map))
    }

    fn solve_2(&self, input: &str) -> PartResult {
        let map = Map::parse_bytes(input, Cell::from);

        let map = solve(map).unwrap();

        PartResult::new(compute_cost(&map))
    }
}

fn solve(mut map: Map<Cell>) -> Option<Map<Cell>> {
    let updated = solve_trivial_damaged_cells(&mut map);

    if updated.iter().any(|p| invalid_cycle(&map, *p)) {
        return None;
    }

    if map.iter().all(|(_, v)| !matches!(v, Cell::Damaged)) {
        return Some(map);
    }

    for (p, _) in map.iter().filter(|(_p, v)| matches!(v, Cell::Damaged)) {
        let adjacent = adjacent_comming_in(&map, p);
        // Skip points not connected to anything
        if adjacent.iter().all(|a| matches!(a, None | Some(false))) {
            continue;
        }
        let possibilities = Cell::traces()
            .iter()
            .filter_map(|trace| trace.could_fit(adjacent).then_some(trace))
            .collect_vec();

        for trace in possibilities {
            let mut m = map.clone();
            m[p] = *trace;
            if invalid_cycle(&m, p) {
                continue;
            }
            if let Some(m) = solve(m) {
                return Some(m);
            }
        }
    }

    None
}

fn invalid_cycle(map: &Map<Cell>, start: Vec2) -> bool {
    let Some(c) = map.get(start) else {
        return false;
    };

    let mut visited = 1;
    let mut current = start;
    let mut next = start
        + match c {
            Cell::Obstruction | Cell::Damaged => unreachable!(),
            Cell::Vertical | Cell::BR | Cell::BL => Vec2::SOUTH,
            Cell::AR | Cell::AL => Vec2::NORTH,
            Cell::Horizontal => Vec2::EAST,
        };

    while next != start {
        let dir = current - next;
        current = next;

        next = current
            + match (map.get(next).unwrap(), dir) {
                (Cell::Vertical, dir) | (Cell::Horizontal, dir) => dir * -1,
                (Cell::AL, Vec2::NORTH) => Vec2::WEST,
                (Cell::AL, Vec2::WEST) => Vec2::NORTH,
                (Cell::AR, Vec2::NORTH) => Vec2::EAST,
                (Cell::AR, Vec2::EAST) => Vec2::NORTH,
                (Cell::BL, Vec2::SOUTH) => Vec2::WEST,
                (Cell::BL, Vec2::WEST) => Vec2::SOUTH,
                (Cell::BR, Vec2::SOUTH) => Vec2::EAST,
                (Cell::BR, Vec2::EAST) => Vec2::SOUTH,
                (Cell::Damaged, _) => return false,
                a => unreachable!("{map}\n {}: {:?}, {visited}", current, a),
            };

        visited += 1;
    }

    visited
        != (map.len()
            - map
                .iter()
                .filter(|(_, c)| matches!(c, Cell::Obstruction))
                .count())
}

fn solve_trivial_damaged_cells(map: &mut Map<Cell>) -> HashSet<Vec2> {
    let mut updated = HashSet::new();
    loop {
        let to_update = map
            .iter()
            .filter(|(_, v)| matches!(**v, Cell::Damaged))
            .filter_map(|(p, _)| {
                let adjacent = adjacent_comming_in(map, p);

                const T: Option<bool> = Some(true);
                const F: Option<bool> = Some(false);
                let to_add = match adjacent {
                    [T, T, _, _] | [_, _, F, F] => Cell::AR,
                    [_, T, T, _] | [F, _, _, F] => Cell::BR,
                    [_, _, T, T] | [F, F, _, _] => Cell::BL,
                    [T, _, _, T] | [_, F, F, _] => Cell::AL,
                    [T, _, T, _] | [_, F, _, F] => Cell::Vertical,
                    [_, T, _, T] | [F, _, F, _] => Cell::Horizontal,
                    _ => return None,
                };

                if !to_add.could_fit(adjacent) {
                    return None;
                }

                Some((p, to_add))
            })
            .collect_vec();

        for (p, v) in &to_update {
            map[*p] = *v;
        }

        if to_update.is_empty() {
            break updated;
        }

        updated.extend(to_update.into_iter().map(|(p, _)| p));
    }
}

fn adjacent_comming_in(map: &Map<Cell>, p: Vec2) -> [Option<bool>; 4] {
    [Vec2::NORTH, Vec2::EAST, Vec2::SOUTH, Vec2::WEST]
        .map(|a| map.get(p + a).map_or(Some(false), |v| v.goes_to(a * -1)))
}

fn compute_cost(map: &Map<Cell>) -> i64 {
    map.iter()
        .map(|(Vec2 { x, y }, v)| {
            let cost = v.cost();
            let factor = 1 + x * 1000 + y;

            cost * factor
        })
        .sum::<i64>()
}

const EXAMPLE: &str = indoc! {"
    ...#..
    ......
    F...F.
    L..7..
    ......
    ...#..
"};

const TINY: &str = indoc! {"
    F-7
    |#|
    L-J
"};

const BIG: &str = indoc! {"
    ..........
    .|.F..|...
    ..|....-..
    ...L.F-..J
    L...#...-.
    .....-...|
    ..7#L..|..
    |.........
    ..||..-.-.
    ..........
"};

register_examples!(
    part_1: EXAMPLE => "290521",
    part_1: TINY => "50104",
    part_1: BIG => "1853455",
    part_2: EXAMPLE => "662985",
    part_2: BIG => "2663193",
);
