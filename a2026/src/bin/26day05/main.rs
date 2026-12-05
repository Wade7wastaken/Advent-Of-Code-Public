use std::collections::{HashMap, HashSet};

use lib::{DigitIter, itertools::Itertools};

fn main() {
    let input = include_str!("./input.txt").trim();
    println!("{}", part1(input));
    println!("{}", part2(input));
}

fn calc(c: Vec<&&str>, nums: &mut HashSet<u32>) {
    let mut iter = DigitIter::new(0);
    println!("{c:?}");
    for instr in c {
        let i = instr.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
        if let Some(a) = i.strip_prefix('*') {
            iter = DigitIter::new(iter.value() * a.parse::<u32>().unwrap());
            continue;
        }
        if let Some(a) = i.strip_prefix('/') {
            iter = DigitIter::new(iter.value() / a.parse::<u32>().unwrap());
            continue;
        }
        if let Some((a, b)) = i.split_once("->") {
            iter = DigitIter::new(
                iter.value()
                    .to_string()
                    .replace(a, b)
                    .parse::<u32>()
                    .unwrap(),
            );
            continue;
        }
        if i == "oct" {
            iter = DigitIter::new(format!("{:o}", iter.value()).parse().unwrap());
            continue;
        }
        if i == "bksp" {
            iter.next_back();
            continue;
        }
        iter.add_right(i.parse::<u32>().unwrap());
    }
    nums.insert(iter.value());
}

fn part1(input: &str) -> u32 {
    let mut nums = HashSet::new();
    let all_instrs = input.split_ascii_whitespace().collect_vec();
    for i1 in &all_instrs {
        calc(vec![i1], &mut nums);
        for i2 in &all_instrs {
            calc(vec![i1, i2], &mut nums);
            for i3 in &all_instrs {
                calc(vec![i1, i2, i3], &mut nums);
            }
        }
    }

    nums.into_iter().sum()
}

fn part2(input: &str) -> u32 {
    fn dp(iter: DigitIter, depth: usize, fastest: &mut HashMap<u32, usize>, instrs: &Vec<&str>) {
        if iter.length > 4 {
            return;
        }
        if let Some(earlier) = fastest.get(&iter.value())
            && *earlier <= depth
        {
            return;
        }
        fastest.insert(iter.value(), depth);

        for instr in instrs {
            let i = instr.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
            if let Some(a) = i.strip_prefix('*') {
                dp(
                    DigitIter::new(iter.value() * a.parse::<u32>().unwrap()),
                    depth + 1,
                    fastest,
                    instrs,
                );
                continue;
            }
            if let Some(a) = i.strip_prefix('/') {
                dp(
                    DigitIter::new(iter.value() / a.parse::<u32>().unwrap()),
                    depth + 1,
                    fastest,
                    instrs,
                );
                continue;
            }
            if let Some((a, b)) = i.split_once("->") {
                dp(
                    DigitIter::new(
                        iter.value()
                            .to_string()
                            .replace(a, b)
                            .parse::<u32>()
                            .unwrap(),
                    ),
                    depth + 1,
                    fastest,
                    instrs,
                );
                continue;
            }
            if i == "oct" {
                dp(
                    DigitIter::new(format!("{:o}", iter.value()).parse().unwrap()),
                    depth + 1,
                    fastest,
                    instrs,
                );
                continue;
            }
            if i == "bksp" {
                let mut clone = iter.clone();
                clone.next_back();
                dp(clone, depth + 1, fastest, instrs);
                continue;
            }
            dp(
                iter.clone().added_right(i.parse::<u32>().unwrap()),
                depth + 1,
                fastest,
                instrs,
            );
        }
    }

    let mut fastest = HashMap::new();
    let instrs = input.split_ascii_whitespace().collect_vec();
    dp(DigitIter::new(0), 0, &mut fastest, &instrs);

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
