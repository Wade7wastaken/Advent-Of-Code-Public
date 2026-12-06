use std::collections::{HashMap, HashSet};

use lib::{CollectDigits, DigitIter, itertools::Itertools, tern};

fn main() {
    let input = include_str!("./input.txt").trim();
    println!("{}", part1(input));
    println!("{}", part2(input));
}

#[derive(Debug)]
enum Instruction {
    Lit(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

fn replace(n: u32, a: u32, b: u32) -> u32 {
    DigitIter::new(n)
        .map(|d| tern!(u32::from(d) == a, b, u32::from(d)))
        .collect_digits()
}

fn oct(mut n: u32) -> u32 {
    let mut res = DigitIter::empty();
    while n > 0 {
        res.add_left(n % 8);
        n /= 8;
    }
    res.value()
}

const fn bksp(n: u32) -> u32 {
    n / 10
}

fn parse_instr(instr: &str) -> Instruction {
    let i = instr.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
    if let Some(a) = i.strip_prefix('*') {
        return Instruction::Mul(a.parse().unwrap());
    }
    if let Some(a) = i.strip_prefix('/') {
        return Instruction::Div(a.parse().unwrap());
    }
    if let Some((a, b)) = i.split_once("->") {
        return Instruction::Replace(a.parse().unwrap(), b.parse().unwrap());
    }
    if i == "oct" {
        return Instruction::Oct;
    }
    if i == "bksp" {
        return Instruction::Bksp;
    }
    Instruction::Lit(i.parse().unwrap())
}

impl Instruction {
    fn apply(&self, n: u32) -> u32 {
        match self {
            Instruction::Lit(a) => n * 10 + a,
            Instruction::Mul(a) => n * a,
            Instruction::Div(a) => n / a,
            Instruction::Replace(a, b) => replace(n, *a, *b),
            Instruction::Oct => oct(n),
            Instruction::Bksp => bksp(n),
        }
    }
}

fn calc(c: &[&Instruction], nums: &mut HashSet<u32>) {
    let mut n = 0;
    for instr in c {
        n = instr.apply(n);
    }
    nums.insert(n);
}

fn part1(input: &str) -> u32 {
    let mut nums = HashSet::new();
    let all_instrs = input
        .split_ascii_whitespace()
        .map(parse_instr)
        .collect_vec();
    for i1 in &all_instrs {
        calc(&[i1], &mut nums);
        for i2 in &all_instrs {
            calc(&[i1, i2], &mut nums);
            for i3 in &all_instrs {
                calc(&[i1, i2, i3], &mut nums);
            }
        }
    }

    nums.into_iter().sum()
}

fn part2(input: &str) -> u32 {
    fn dp(n: u32, depth: usize, fastest: &mut HashMap<u32, usize>, instrs: &Vec<Instruction>) {
        if DigitIter::new(n).length > 4 {
            return;
        }
        if let Some(earlier) = fastest.get(&n)
            && *earlier <= depth
        {
            return;
        }
        fastest.insert(n, depth);

        for instr in instrs {
            dp(instr.apply(n), depth + 1, fastest, instrs);
        }
    }

    let instrs = input
        .split_ascii_whitespace()
        .map(parse_instr)
        .collect_vec();

    let mut fastest = HashMap::new();
    dp(0, 0, &mut fastest, &instrs);

    fastest.into_keys().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let input = include_str!("./input.txt").trim();
        assert_eq!(part1(input), 24948);
        assert_eq!(part2(input), 37933554);
    }
}
