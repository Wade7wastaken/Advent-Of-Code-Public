use std::rc::Rc;

use lib::{
    a_star_score,
    itertools::Itertools,
    z3::{Optimize, ast::Int},
};

fn main() {
    let input = include_str!("./input.txt").trim();
    println!("{}", part1(input));
    println!("{}", part2(input));
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Machine {
    lights: u32,
    buttons: Rc<[Vec<usize>]>,
    joltage: Rc<[usize]>,
}

fn parse_machine(l: &str) -> Machine {
    let seg = l.split_ascii_whitespace().collect_vec();
    let [lights_str, ref buttons_str @ .., joltage_str] = seg[..] else {
        panic!("Not enough segments")
    };

    let mut lights = 0;

    for b in lights_str
        .strip_prefix('[')
        .unwrap()
        .strip_suffix(']')
        .unwrap()
        .bytes()
        .rev()
    {
        lights *= 2;
        if b == b'#' {
            lights += 1;
        }
    }

    let buttons = buttons_str
        .iter()
        .map(|b| {
            b.strip_prefix('(')
                .unwrap()
                .strip_suffix(')')
                .unwrap()
                .split(',')
                .map(|n| n.parse().unwrap())
                .collect()
        })
        .collect();

    let joltage = joltage_str
        .strip_prefix('{')
        .unwrap()
        .strip_suffix('}')
        .unwrap()
        .split(',')
        .map(|n| n.parse().unwrap())
        .collect();

    Machine {
        lights,
        buttons,
        joltage,
    }
}

fn neighbors(machine: &Machine) -> Vec<(Machine, u32)> {
    let mut res = vec![];
    for b in machine.buttons.iter() {
        let mut new_state = machine.clone();
        for c in b {
            new_state.lights ^= 1 << *c;
        }
        res.push((new_state, 1));
    }

    res
}

fn part1(input: &str) -> u32 {
    input
        .lines()
        .map(parse_machine)
        .map(|machine| {
            a_star_score(
                vec![Machine {
                    lights: 0,
                    buttons: machine.buttons.clone(),
                    joltage: machine.joltage.clone(),
                }],
                |m| m.lights == machine.lights,
                neighbors,
                |_| 0,
            )
            .unwrap()
        })
        .sum()
}

fn part2(input: &str) -> u32 {
    input
        .lines()
        .map(parse_machine)
        .map(|machine| {
            let button_vars = (0..machine.buttons.len())
                .map(|b| Int::fresh_const(&b.to_string()))
                .collect_vec();
            let opt = Optimize::new();

            for button in &button_vars {
                opt.assert(button.ge(0));
            }

            for (i, joltage) in machine.joltage.iter().enumerate() {
                opt.assert(
                    machine
                        .buttons
                        .iter()
                        .enumerate()
                        .filter(|(_, button)| button.contains(&i))
                        .map(|(button_idx, _)| &button_vars[button_idx])
                        .sum::<Int>()
                        .eq((*joltage) as i32),
                );
            }

            let sum = button_vars.iter().sum::<Int>();
            opt.minimize(&sum);
            opt.check(&[]);
            let model = opt.get_model().unwrap();
            model.eval(&sum, false).unwrap().as_i64().unwrap() as u32
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let input = include_str!("./input.txt").trim();
        assert_eq!(part1(input), 500);
        assert_eq!(part2(input), 19763);
    }
}
