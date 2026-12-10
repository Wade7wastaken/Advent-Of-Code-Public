use std::collections::HashSet;

use lib::{Dir, Entity, Grid, Point2, a_star_single, itertools::Itertools};

fn main() {
    let input = include_str!("./input.txt").trim();
    // println!("{}", part1(input));
    println!("{}", part2(input));
}

fn part1(input: &str) -> usize {
    let mut g = Grid::from_bytes(input).unwrap();

    let mut did_anything;

    loop {
        did_anything = false;
        for p in g.positions() {
            let c = g.get(p).unwrap();
            if *c != b'.' {
                continue;
            }
            let ortho = Dir::ORTHO
                .into_iter()
                .flat_map(|d| p.apply(d).map(|p2| (p2, d)))
                .flat_map(|(p2, d)| g.get(p2).map(|c| (c, d)))
                .filter(|(c, d)| match *d {
                    Dir::East => matches!(c, b'.' | b'-' | b'7' | b'J'),
                    Dir::West => matches!(c, b'.' | b'-' | b'F' | b'L'),
                    Dir::North => matches!(c, b'.' | b'|' | b'F' | b'7'),
                    Dir::South => matches!(c, b'.' | b'|' | b'L' | b'J'),
                })
                .map(|(c, d)| d)
                .collect_vec();

            // println!("{p}: {ortho:?}");

            let c2 = match ortho[..] {
                [Dir::North, Dir::South] => Some(b'|'),
                [Dir::East, Dir::West] => Some(b'-'),
                [Dir::East, Dir::South] => Some(b'F'),
                [Dir::West, Dir::South] => Some(b'7'),
                [Dir::East, Dir::North] => Some(b'L'),
                [Dir::West, Dir::North] => Some(b'J'),
                _ => None,
            };
            if let Some(c2) = c2 {
                did_anything = true;

                g.set(p, c2).unwrap();
            }

            let ortho = Dir::ORTHO
                .into_iter()
                .flat_map(|d| p.apply(d).map(|p2| (p2, d)))
                .flat_map(|(p2, d)| g.get(p2).map(|c| (c, d)))
                .filter(|(c, d)| match *d {
                    Dir::East => matches!(c, b'-' | b'7' | b'J'),
                    Dir::West => matches!(c, b'-' | b'F' | b'L'),
                    Dir::North => matches!(c, b'|' | b'F' | b'7'),
                    Dir::South => matches!(c, b'|' | b'L' | b'J'),
                })
                .map(|(c, d)| d)
                .collect_vec();

            let c2 = match ortho[..] {
                [Dir::North, Dir::South] => Some(b'|'),
                [Dir::East, Dir::West] => Some(b'-'),
                [Dir::East, Dir::South] => Some(b'F'),
                [Dir::West, Dir::South] => Some(b'7'),
                [Dir::East, Dir::North] => Some(b'L'),
                [Dir::West, Dir::North] => Some(b'J'),
                _ => None,
            };
            if let Some(c2) = c2 {
                did_anything = true;

                g.set(p, c2).unwrap();
            }
        }
        if !did_anything {
            break;
        }
    }

    g.enumerate()
        .map(|(p, c)| {
            (1 + p.y + 1000 * p.x)
                * match *c {
                    b'|' => 2,
                    b'-' => 3,
                    b'F' => 5,
                    b'7' => 7,
                    b'L' => 11,
                    b'J' => 13,
                    _ => 0,
                }
        })
        .sum()

    // println!("{}", g.map(|c| c as char));

    // 4
}

fn dp(g: &mut Grid<u8>) {
    let find = g.find(&b'.');
    let Some(p) = find else {
        let mut g2 = g.clone();
        let mut en = Entity::new_on_grid((0, 0), Dir::South, &g2).unwrap().step_bounded().unwrap();
        g2.set((0, 0), b'.');

        while *g2.get(en).unwrap() != b'.' {
            // println!("{}", g2.clone().map(|c| c as char));
            // println!();
            let c = *g2.get(en).unwrap();
            let new_dir = match (c, en.dir()) {
                (b'|' | b'-', _) => en.dir(),
                (b'F', Dir::North) => Dir::East,
                (b'F', Dir::West) => Dir::South,
                (b'7', Dir::North) => Dir::West,
                (b'7', Dir::East) => Dir::South,
                (b'L', Dir::South) => Dir::East,
                (b'L', Dir::West) => Dir::North,
                (b'J', Dir::South) => Dir::West,
                (b'J', Dir::East) => Dir::North,
                (a, b) => {
                    println!("{}, {}", a as char, b);
                    return;
                }
            };
            g2.set(en, b'.');
            en = en.set_dir(new_dir).step_bounded().unwrap();
        }


        // println!("SOLUTION!");


        if g2.iter().all(|x| *x == b'.' || *x == b'#') {
            let cost: usize = g.enumerate()
                .map(|(p, c)| {
                    (1 + p.y + 1000 * p.x)
                        * match *c {
                            b'|' => 2,
                            b'-' => 3,
                            b'F' => 5,
                            b'7' => 7,
                            b'L' => 11,
                            b'J' => 13,
                            _ => 0,
                        }
                })
                .sum();
    
            println!("{cost}");
            return;
        }
        return;
        
        
    };

    let ortho = Dir::ORTHO
        .into_iter()
        .flat_map(|d| p.apply(d).map(|p2| (p2, d)))
        .flat_map(|(p2, d)| g.get(p2).map(|c| (c, d)))
        .filter(|(c, d)| match *d {
            Dir::East => matches!(c, b'.' | b'-' | b'7' | b'J'),
            Dir::West => matches!(c, b'.' | b'-' | b'F' | b'L'),
            Dir::North => matches!(c, b'.' | b'|' | b'F' | b'7'),
            Dir::South => matches!(c, b'.' | b'|' | b'L' | b'J'),
        })
        .map(|(c, d)| (d, *c != b'.')) // must_use
        .collect_vec();

    let (must_use, can_use): (Vec<_>, Vec<_>) = ortho.into_iter().partition(|(_, must_use)| *must_use);
    let must_use = must_use.into_iter().map(|(a, b)| a).collect_vec();
    let can_use = can_use.into_iter().map(|(a, b)| a).collect_vec();

    if must_use.len() == 2 {
        let c2 = match must_use[..] {
            [Dir::North, Dir::South] =>(b'|'),
            [Dir::East, Dir::West] =>  (b'-'),
            [Dir::East, Dir::South] => (b'F'),
            [Dir::West, Dir::South] => (b'7'),
            [Dir::East, Dir::North] => (b'L'),
            [Dir::West, Dir::North] => (b'J'),
            _ => panic!(),
        };
        
        g.set(p, c2);
        dp(g);
        g.set(p, b'.');
    }

    if must_use.len() == 1 {
        for can in &can_use {
            let mut dirs = [must_use[0], *can];
            dirs.sort_by_key(|x| x.idx());
            let c2 = match dirs {
                [Dir::North, Dir::South] =>(b'|'),
                [Dir::East, Dir::West] =>  (b'-'),
                [Dir::East, Dir::South] => (b'F'),
                [Dir::West, Dir::South] => (b'7'),
                [Dir::East, Dir::North] => (b'L'),
                [Dir::West, Dir::North] => (b'J'),
                _ => panic!("{:?}", dirs),
            };
            g.set(p, c2);
            dp(g);
            g.set(p, b'.');
        }
    }

    if must_use.len() == 0 {
        for mut dirs in can_use.into_iter().combinations(2) {
            dirs.sort_by_key(|x| x.idx());
            let c2 = match dirs[..] {
                [Dir::North, Dir::South] =>(b'|'),
                [Dir::East, Dir::West] =>  (b'-'),
                [Dir::East, Dir::South] => (b'F'),
                [Dir::West, Dir::South] => (b'7'),
                [Dir::East, Dir::North] => (b'L'),
                [Dir::West, Dir::North] => (b'J'),
                _ => panic!(),
            };
            g.set(p, c2);
            dp(g);
            g.set(p, b'.');
        }
    }
}

fn part2(input: &str) -> usize {
    let mut g = Grid::from_bytes(input).unwrap();


    let mut did_anything;

    loop {
        did_anything = false;
        for p in g.positions() {
            let c = g.get(p).unwrap();
            if *c != b'.' {
                continue;
            }
            let ortho = Dir::ORTHO
                .into_iter()
                .flat_map(|d| p.apply(d).map(|p2| (p2, d)))
                .flat_map(|(p2, d)| g.get(p2).map(|c| (c, d)))
                .filter(|(c, d)| match *d {
                    Dir::East => matches!(c, b'.' | b'-' | b'7' | b'J'),
                    Dir::West => matches!(c, b'.' | b'-' | b'F' | b'L'),
                    Dir::North => matches!(c, b'.' | b'|' | b'F' | b'7'),
                    Dir::South => matches!(c, b'.' | b'|' | b'L' | b'J'),
                })
                .map(|(c, d)| d)
                .collect_vec();

            // println!("{p}: {ortho:?}");

            let c2 = match ortho[..] {
                [Dir::North, Dir::South] => Some(b'|'),
                [Dir::East, Dir::West] => Some(b'-'),
                [Dir::East, Dir::South] => Some(b'F'),
                [Dir::West, Dir::South] => Some(b'7'),
                [Dir::East, Dir::North] => Some(b'L'),
                [Dir::West, Dir::North] => Some(b'J'),
                _ => None,
            };
            if let Some(c2) = c2 {
                did_anything = true;

                g.set(p, c2).unwrap();
            }

            let ortho = Dir::ORTHO
                .into_iter()
                .flat_map(|d| p.apply(d).map(|p2| (p2, d)))
                .flat_map(|(p2, d)| g.get(p2).map(|c| (c, d)))
                .filter(|(c, d)| match *d {
                    Dir::East => matches!(c, b'-' | b'7' | b'J'),
                    Dir::West => matches!(c, b'-' | b'F' | b'L'),
                    Dir::North => matches!(c, b'|' | b'F' | b'7'),
                    Dir::South => matches!(c, b'|' | b'L' | b'J'),
                })
                .map(|(c, d)| d)
                .collect_vec();

            let c2 = match ortho[..] {
                [Dir::North, Dir::South] => Some(b'|'),
                [Dir::East, Dir::West] => Some(b'-'),
                [Dir::East, Dir::South] => Some(b'F'),
                [Dir::West, Dir::South] => Some(b'7'),
                [Dir::East, Dir::North] => Some(b'L'),
                [Dir::West, Dir::North] => Some(b'J'),
                _ => None,
            };
            if let Some(c2) = c2 {
                did_anything = true;

                g.set(p, c2).unwrap();
            }
        }
        if !did_anything {
            break;
        }
    }

    dp(&mut g);

    panic!();


    let res = a_star_single(vec![g], |g| g.count(&b'.') == 0, |g|  {
        let p = g.find(&b'.').unwrap();


        let ortho = Dir::ORTHO
            .into_iter()
            .flat_map(|d| p.apply(d).map(|p2| (p2, d)))
            .flat_map(|(p2, d)| g.get(p2).map(|c| (c, d)))
            .filter(|(c, d)| match *d {
                Dir::East => matches!(c, b'.' | b'-' | b'7' | b'J'),
                Dir::West => matches!(c, b'.' | b'-' | b'F' | b'L'),
                Dir::North => matches!(c, b'.' | b'|' | b'F' | b'7'),
                Dir::South => matches!(c, b'.' | b'|' | b'L' | b'J'),
            })
            .map(|(c, d)| (d, *c != b'.')) // must_use
            .collect_vec();

        let (must_use, can_use): (Vec<_>, Vec<_>) = ortho.into_iter().partition(|(_, must_use)| *must_use);
        let must_use = must_use.into_iter().map(|(a, b)| a).collect_vec();
        let can_use = can_use.into_iter().map(|(a, b)| a).collect_vec();

        let mut output = vec![];

        if must_use.len() == 2 {
            let c2 = match must_use[..] {
                [Dir::North, Dir::South] =>(b'|'),
                [Dir::East, Dir::West] =>  (b'-'),
                [Dir::East, Dir::South] => (b'F'),
                [Dir::West, Dir::South] => (b'7'),
                [Dir::East, Dir::North] => (b'L'),
                [Dir::West, Dir::North] => (b'J'),
                _ => panic!(),
            };
            let mut g = g.clone();
            g.set(p, c2);
            output.push((g, 1));
        }

        if must_use.len() == 1 {
            for can in &can_use {
                let mut dirs = [must_use[0], *can];
                dirs.sort_by_key(|x| x.idx());
                let c2 = match dirs {
                    [Dir::North, Dir::South] =>(b'|'),
                    [Dir::East, Dir::West] =>  (b'-'),
                    [Dir::East, Dir::South] => (b'F'),
                    [Dir::West, Dir::South] => (b'7'),
                    [Dir::East, Dir::North] => (b'L'),
                    [Dir::West, Dir::North] => (b'J'),
                    _ => panic!("{:?}", dirs),
                };
                let mut g = g.clone();
                g.set(p, c2);
                output.push((g, 1));
            }
        }

        if must_use.len() == 0 {
            for mut dirs in can_use.into_iter().combinations(2) {
                dirs.sort_by_key(|x| x.idx());
                let c2 = match dirs[..] {
                    [Dir::North, Dir::South] =>(b'|'),
                    [Dir::East, Dir::West] =>  (b'-'),
                    [Dir::East, Dir::South] => (b'F'),
                    [Dir::West, Dir::South] => (b'7'),
                    [Dir::East, Dir::North] => (b'L'),
                    [Dir::West, Dir::North] => (b'J'),
                    _ => panic!(),
                };
                let mut g = g.clone();
                g.set(p, c2);
                output.push((g, 1));
            }
        }
        
        output
    }, |_| 0).unwrap();

    let fin = res.end();

    
    fin.enumerate()
        .map(|(p, c)| {
            (1 + p.y + 1000 * p.x)
                * match *c {
                    b'|' => 2,
                    b'-' => 3,
                    b'F' => 5,
                    b'7' => 7,
                    b'L' => 11,
                    b'J' => 13,
                    _ => 0,
                }
        })
        .sum()

    // println!("{}", fin.clone().map(|c| c as char));

    // 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let input = include_str!("./input.txt").trim();
        // assert_eq!(part1(input), todo!());
        // assert_eq!(part2(input), todo!());
    }
}
