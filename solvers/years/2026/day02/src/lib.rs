use common::prelude::*;

register_solver!(Solver);
pub struct Solver;

const COLOR_COUNT: i32 = 6;

fn color_to_index(color: u8) -> i32 {
    match color {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

fn distance(pos: i32, color: u8) -> i32 {
    (color_to_index(color) - pos - 1).rem_euclid(COLOR_COUNT) + 1
}

impl DualDaySolver for Solver {
    fn solve_1(&self, input: &str) -> PartResult {
        let mut pos = 0;
        for color in input.as_bytes().iter().copied() {
            pos += distance(pos, color);
        }

        PartResult::new(pos)
    }

    fn solve_2(&self, input: &str) -> PartResult {
        let mut has_color = [false; COLOR_COUNT as usize];
        for color in input.as_bytes() {
            has_color[color_to_index(*color) as usize] = true;
        }

        let mut res = input.len() as i32 * COLOR_COUNT;
        let mut lost = 0;
        for h in has_color {
            if h {
                res -= lost;
                lost = 1;
            } else {
                lost += 1;
            }
        }

        PartResult::new(res)
    }
}

const EXAMPLE_1: &str = indoc! {"
    obbvb
"};

const EXAMPLE_2: &str = indoc! {"
    rybryb
"};

register_examples!(
    part_1: EXAMPLE_1 => 16,
    part_2: EXAMPLE_2 => 32,
);
