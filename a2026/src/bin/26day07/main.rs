use std::collections::HashMap;

use lib::{
    Point2,
    itertools::Itertools,
    z3::{self, ast::Real},
};

fn main() {
    let input = include_str!("./input.txt").trim();
    println!("{}", part1(input));
    println!("{}", part2(input));
}

fn part1(input: &str) -> String {
    fn search(key: &str, instrs: &HashMap<&str, &str>) -> Point2<i32> {
        println!("{key}");
        let dest = instrs.get(key).unwrap();

        match dest.split_ascii_whitespace().collect_vec()[..] {
            ["at", coords] => {
                let (x, y) = coords.split_once(',').unwrap();
                Point2::new(x.parse().unwrap(), y.parse().unwrap())
            }
            [offset, "from", parent] => {
                let (ox, oy) = offset.split_once(',').unwrap();
                let o = Point2::new(ox.parse().unwrap(), oy.parse().unwrap());
                search(parent, instrs) + o
            }
            ["between", x, "and", y] => {
                let x_loc = search(x, instrs);
                let y_loc = search(y, instrs);
                (x_loc + y_loc) / 2
            }
            _ => panic!("{}", dest),
        }
    }
    let instrs: HashMap<&str, &str> = input
        .lines()
        .map(|l| l.split_once(" is ").unwrap())
        .collect();

    let (x, y) = search("SHOVEL", &instrs).into_tuple();

    format!("{x},{y}")
}

enum Instr<'a> {
    Imm(Point2<i32>),
    Offset(Point2<i32>, &'a str),
    Between(&'a str, &'a str),
}

fn part2(input: &str) -> String {
    let mut pos: HashMap<&str, (Real, Real)> = HashMap::new();

    let instrs: Vec<(&str, Instr)> = input
        .lines()
        .map(|l| l.split_once(" is ").unwrap())
        .map(
            |(name, instr)| match instr.split_ascii_whitespace().collect_vec()[..] {
                ["at", coords] => {
                    let (x, y) = coords.split_once(',').unwrap();
                    (
                        name,
                        Instr::Imm(Point2::new(x.parse().unwrap(), y.parse().unwrap())),
                    )
                }
                [offset, "from", parent] => {
                    let (ox, oy) = offset.split_once(',').unwrap();
                    let o = Point2::new(ox.parse().unwrap(), oy.parse().unwrap());

                    (name, Instr::Offset(o, parent))
                }
                ["between", x, "and", y] => (name, Instr::Between(x, y)),
                _ => panic!(),
            },
        )
        .collect();

    let solver = z3::Solver::new();

    let mut get = |name| {
        pos.entry(name)
            .or_insert((
                Real::fresh_const(&format!("{name}x")),
                Real::fresh_const(&format!("{name}y")),
            ))
            .clone()
    };

    for (start, instr) in instrs {
        let s = get(start);
        match instr {
            Instr::Imm(point2) => {
                solver.assert(s.0.eq(Real::from_rational(i64::from(point2.x), 1)));
                solver.assert(s.1.eq(Real::from_rational(i64::from(point2.y), 1)));
            }
            Instr::Offset(offset, parent) => {
                let p = get(parent);
                solver.assert(s.0.eq(&p.0 + Real::from_rational(i64::from(offset.x), 1)));
                solver.assert(s.1.eq(&p.1 + Real::from_rational(i64::from(offset.y), 1)));
            }
            Instr::Between(a, b) => {
                let xa = get(a);
                let xb = get(b);
                let sum_x = &xa.0 + &xb.0;
                let sum_y = &xa.1 + &xb.1;
                solver.assert((s.0 * Real::from_rational(2, 1)).eq(&sum_x));
                solver.assert((s.1 * Real::from_rational(2, 1)).eq(&sum_y));
            }
        }
    }

    solver.check();
    let model = solver.get_model().unwrap();
    let x = model
        .eval(&pos.get("X").unwrap().0, true)
        .unwrap()
        .approx_f64();
    let y = model
        .eval(&pos.get("X").unwrap().1, true)
        .unwrap()
        .approx_f64();

    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let input = include_str!("./input.txt").trim();
        assert_eq!(part1(input), "11830,11144");
        assert_eq!(part2(input), "12567,15474");
    }
}
