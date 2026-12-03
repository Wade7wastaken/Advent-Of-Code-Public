use std::collections::HashSet;

use lib::{Dir, Entity, Grid, Offset, Vec2, itertools::Itertools};

fn main() {
    let input = include_str!("./input.txt").trim();
    println!("{}", part1(input));
    println!("{}", part2(input));
}

fn part1(input: &str) -> u32 {
    let g = Grid::from_bytes(input).unwrap().map(|c| c == b'#');

    let mut squares = 0;

    for p in g.positions() {
        let c = g.get(p).unwrap();
        if !c {
            continue;
        }
        let mut en = Entity::new_on_grid(p, Dir::South, &g).unwrap();
        let mut steps_down = 0;
        while let Some(down) = en.step_bounded() {
            steps_down += 1;
            en = down;
            if !g.get(en).unwrap() {
                continue;
            }
            let mut steps_right = 0;
            let mut en_right = en.set_dir(Dir::East);
            while let Some(right) = en_right.step_bounded() {
                steps_right += 1;
                en_right = right;
                if !g.get(en_right).unwrap() {
                    continue;
                }
                if *g.get(p.apply_n(Dir::East, steps_right).unwrap()).unwrap()
                    && steps_right == steps_down
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn part2(input: &str) -> u32 {
    let g = Grid::from_bytes(input).unwrap().map(|c| c == b'#');

    let mut squares = HashSet::new();
    let mut square_count = 0;

    for (p1, c) in g.enumerate() {
        if !c {
            continue;
        }

        'outer: for p2 in g
            .enumerate()
            .filter(|(p2, c)| **c && p2.y > p1.y)
            .map(|(p, _)| p)
        {
            let dir = Vec2::between(p1, p2).unwrap();
            let Some(p3) = p2.apply(dir.turn_left()) else {
                continue;
            };
            if g.get(p3) != Some(&true) {
                continue;
            }
            let Some(p4) = p3.apply(dir.turn_left().turn_left()) else {
                continue;
            };
            if g.get(p4) != Some(&true) {
                continue;
            }

            let perm = [p1, p2, p3, p4].into_iter().permutations(4).collect_vec();

            for p in &perm {
                if squares.contains(p) {
                    continue 'outer;
                }
            }

            for p in perm {
                squares.insert(p);
            }

            square_count += 1;
        }
    }

    square_count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let input = include_str!("./input.txt").trim();
        assert_eq!(part1(input), 316);
        assert_eq!(part2(input), 1273);
    }
}
