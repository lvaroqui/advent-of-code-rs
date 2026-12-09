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

    fn solve_2(&self, input: &str) -> PartResult {
        let map = parse(input);

        let coords = map
            .iter()
            .filter_map(|(coord, v)| v.then_some(coord))
            .sorted()
            .collect_vec();

        let is_set = |p: Vec2| *map.get(p).unwrap_or(&false);

        let res = coords
            .iter()
            .enumerate()
            .flat_map(|(i, &a)| coords[i + 1..].iter().map(move |&b| (a, b)))
            .filter(|&(a, b)| a.y < b.y)
            .filter(|&(a, b)| {
                let e = b - a;
                // Rotate by 90deg and check if we have the other sides of the square
                let r = vec2(-e.y, e.x);
                is_set(a + r) && is_set(b + r)
            })
            .count();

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
