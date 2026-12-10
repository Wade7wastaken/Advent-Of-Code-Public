use lib::{Dir, Grid, StringTools, a_star_score, a_star_single, itertools::Itertools};

fn main() {
    let input = include_str!("./input.txt").trim();
    println!("{}", part1(input));
    println!("{}", part2(input));
}

fn part1(input: &str) -> u64 {
    input
        .paragraphs()
        .map(|region| {
            println!("{region}");
            let g = Grid::from_bytes(region).unwrap();
            let score = g
                .find_all(&b'S')
                .map(|start| {
                    a_star_score(
                        vec![start],
                        |c| *g.get(*c).unwrap() == b'@',
                        |c| {
                            Dir::ORTHO
                                .into_iter()
                                .filter_map(|dir| c.apply(dir))
                                .filter_map(|c2| {
                                    let cell = g.get(c2)?;
                                    if *cell == b'#' {
                                        return None;
                                    }
                                    Some(c2)
                                })
                                .map(|c2| (c2, 1))
                                .collect_vec()
                        },
                        |_| 0,
                    )
                    .unwrap()
                })
                .sum::<u64>();
            println!("{score}");
            score
        })
        .product()
}

fn part2(input: &str) -> u64 {
    input
        .paragraphs()
        .map(|region| {
            let g = Grid::from_bytes(region).unwrap();
            let starts = g
                .find_all(&b'@')
                .map(|start| {
                    let res = a_star_single(
                        vec![start],
                        |c| *g.get(*c).unwrap() == b'S',
                        |c| {
                            Dir::ORTHO
                                .into_iter()
                                .filter_map(|dir| c.apply(dir))
                                .filter_map(|c2| {
                                    let cell = g.get(c2)?;
                                    if *cell == b'#' {
                                        return None;
                                    }
                                    Some(c2)
                                })
                                .map(|c2| (c2, 1))
                                .collect_vec()
                        },
                        |_| 0,
                    )
                    .unwrap();
                    (start, *res.end())
                })
                .collect_vec();

            a_star_score(
                vec![starts],
                |c| c.iter().all(|c| *g.get(c.0).unwrap() == b'S'),
                |c| {
                    let mut next = vec![];

                    for dir in Dir::ORTHO {
                        let mut new_c = vec![];
                        for c in c {
                            if let Some(stepped) = c.0.apply(dir)
                                && let Some(c2) = g.get(stepped)
                                && *c2 != b'#'
                            {
                                new_c.push((stepped, c.1));
                            } else {
                                new_c.push(*c);
                            }
                        }
                        if new_c != *c {
                            next.push(new_c);
                        }
                    }
                    next.into_iter().map(|x| (x, 1))
                },
                |cs| {
                    cs.iter()
                        .map(|(c, goal)| c.manhattan_dist(*goal))
                        .max()
                        .unwrap()
                },
            )
            .unwrap() as u64
        })
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let input = include_str!("./input.txt").trim();
        assert_eq!(part1(input), 31990333440);
        assert_eq!(part2(input), 705196800);
    }
}
