use common::{
    map::{vec2, Map, Vec2},
    prelude::*,
};

use itertools::Itertools;

register_solver!(Solver);
pub struct Solver;

impl DualDaySolver for Solver {
    fn solve_1(&self, input: &str) -> PartResult {
        let map = parse(input);

        let res = map
            .iter()
            .map(|(p, v)| {
                if !v {
                    return 0;
                }

                let count = map
                    .iter_from_point(p, Vec2::EAST)
                    .skip(1)
                    .zip(map.iter_from_point(p, Vec2::SOUTH).skip(1))
                    .filter(|((other, v1), (_, v2))| {
                        if !**v1 || !**v2 {
                            return false;
                        }

                        let square_size = other.x - p.x;

                        *map.get(p + vec2(square_size, square_size))
                            .unwrap_or(&false)
                    })
                    .count();

                count
            })
            .sum::<usize>();

        PartResult::new(res)
    }

    /// A quadrilateral is a square iff its diagonals:
    ///   - share their midpoint (so it is a parallelogram),
    ///   - have the same length (so it is also a rectangle),
    ///   - are perpendicular (so it is also a rhombus).
    fn solve_2(&self, input: &str) -> PartResult {
        let map = parse(input);

        let coords = map
            .iter()
            .filter_map(|(coord, v)| v.then_some(coord))
            .sorted()
            .collect_vec();

        // Identify segment that share a midpoints
        let segment_mid_points = coords
            .iter()
            .array_combinations()
            .map(|[a, b]| (*a + *b, *a - *b))
            .into_group_map()
            .into_values();

        // In these, check if some are perpendicular and with the same length
        let res = segment_mid_points
            .map(|candidates| {
                candidates
                    .iter()
                    .copied()
                    .array_combinations()
                    .filter(|[a, b]| a.scalar(*b) == 0 && a.square_norm() == b.square_norm())
                    .count()
            })
            .sum::<usize>();

        PartResult::new(res)
    }
}

fn parse(input: &str) -> Map<bool> {
    let map = Map::new(
        input
            .lines()
            .map(|l| l.bytes().map(|p| p == b'#').collect_vec())
            .collect_vec(),
    );
    map
}

const EXAMPLE_1: &str = indoc! {"
    #...#
    .....
    ..#.#
    .....
    #.#.#
"};

const EXAMPLE_2: &str = indoc! {"
    #.###
    .##.#
    ##.##
    .#.#.
    .##.#
"};

register_examples!(
    part_1: EXAMPLE_1 => 2,
    part_2: EXAMPLE_2 => 5,
);
