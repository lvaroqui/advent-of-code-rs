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

        loop {
            let to_update = map
                .iter()
                .filter(|(_, v)| matches!(**v, Cell::Damaged))
                .filter_map(|(p, _)| {
                    let adjacent = [Vec2::NORTH, Vec2::EAST, Vec2::SOUTH, Vec2::WEST]
                        .map(|a| map.get(p + a).map_or(Some(false), |v| v.goes_to(a * -1)));

                    const T: Option<bool> = Some(true);
                    const F: Option<bool> = Some(false);
                    let to_add = match adjacent {
                        [T, T, _, _] | [_, _, F, F] => Some(Cell::AR),
                        [_, T, T, _] | [F, _, _, F] => Some(Cell::BR),
                        [_, _, T, T] | [F, F, _, _] => Some(Cell::BL),
                        [T, _, _, T] | [_, F, F, _] => Some(Cell::AL),
                        [T, _, T, _] | [_, F, _, F] => Some(Cell::Vertical),
                        [_, T, _, T] | [F, _, F, _] => Some(Cell::Horizontal),
                        _ => None,
                    };

                    to_add.map(|v| (p, v))
                })
                .collect_vec();

            for (p, v) in &to_update {
                map[*p] = *v;
            }

            if to_update.is_empty() {
                break;
            }
        }

        // println!("{}", map);

        let cost = map
            .iter()
            .map(|(Vec2 { x, y }, v)| {
                let cost = v.cost();
                let factor = 1 + x * 1000 + y;

                cost * factor
            })
            .sum::<i64>();

        PartResult::new(cost)
    }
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
