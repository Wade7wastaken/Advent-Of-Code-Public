use std::collections::HashMap;

use lib::{Grid, IteratorExt, Path, Point2, Vec2, a_star_single, itertools::Itertools};

fn main() {
    let input = include_str!("./input.txt").trim();
    println!("{}", part1(input));
    println!("{}", part2(input));
}

fn parse_connection(input: &str) -> HashMap<u32, Vec<u32>> {
    input
        .lines()
        .flat_map(|l| {
            let (start, ends) = l.split_once('-').unwrap();
            let start = start.parse::<u32>().unwrap();
            ends.split(',')
                .map(|n| n.parse::<u32>().unwrap())
                .flat_map(move |end| [(start, end), (end, start)])
        })
        .collect_hashmap(|v| vec![v], Vec::push)
}

fn choose_corners(
    connections: &HashMap<u32, Vec<u32>>,
    size: usize,
) -> impl Iterator<Item = Path<u32>> {
    connections
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| k)
        .sorted()
        .array_combinations()
        .map(|[a, b]| {
            a_star_single(
                vec![*a],
                |c| c == b,
                |c| connections.get(c).unwrap().iter().map(|x| (*x, 1)),
                |_| 0,
            )
            .unwrap()
            .path()
        })
        .filter(move |path| path.0.len() == size)
}

fn part1(input: &str) -> u32 {
    let connections = parse_connection(input);

    let size = connections.len().isqrt();

    let path = choose_corners(&connections, size).next().unwrap();

    let mut next_last_path = vec![];
    let mut last_path = path.0;

    for _ in 1..=size / 2 {
        let mut next_path = vec![];
        for i in 0..size {
            let mut already_used = vec![];
            if i != 0 {
                already_used.push(last_path[i - 1]);
            }
            if i != size - 1 {
                already_used.push(last_path[i + 1]);
            }
            if !next_last_path.is_empty() {
                already_used.push(next_last_path[i]);
            }

            let correct = connections
                .get(&last_path[i])
                .unwrap()
                .iter()
                .filter(|t| !already_used.contains(t))
                .copied()
                .exactly_one()
                .unwrap();
            next_path.push(correct);
        }
        next_last_path = last_path;
        last_path = next_path;
    }

    last_path[size / 2]
}

fn part2(input: &str) -> String {
    let connections = parse_connection(input);

    let size = connections.len().isqrt();

    let (x, y) = choose_corners(&connections, size)
        .find_map(|path| {
            let mut next_last_path = vec![];
            let mut last_path = path.0;

            let mut grid = vec![last_path.clone()];

            for _ in 1..size {
                let mut next_path = vec![];
                for i in 0..size {
                    let mut already_used = vec![];
                    if i != 0 {
                        already_used.push(last_path[i - 1]);
                    }
                    if i != size - 1 {
                        already_used.push(last_path[i + 1]);
                    }
                    if !next_last_path.is_empty() {
                        already_used.push(next_last_path[i]);
                    }

                    let correct = connections
                        .get(&last_path[i])
                        .unwrap()
                        .iter()
                        .filter(|t| !already_used.contains(t))
                        .copied()
                        .exactly_one()
                        .unwrap();
                    next_path.push(correct);
                }
                grid.push(next_path.clone());
                next_last_path = last_path;
                last_path = next_path;
            }

            let g = Grid::new(grid).unwrap();

            let one = g.find(&1).unwrap();
            let two = g.find(&2).unwrap();
            let three = g.find(&3).unwrap();

            if Vec2::between(one, two).unwrap() != Vec2::new(-18, 29) {
                return None;
            }
            if Vec2::between(one, three).unwrap() != Vec2::new(9, 5) {
                return None;
            }
            if Vec2::between(two, three).unwrap() != Vec2::new(27, -24) {
                return None;
            }

            Some(g.find(&2026).unwrap() + (Point2::new(47, 30) - one))
        })
        .unwrap()
        .into_tuple();

    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let input = include_str!("./input.txt").trim();
        assert_eq!(part1(input), 1072);
        assert_eq!(part2(input), "31,38");
    }
}
