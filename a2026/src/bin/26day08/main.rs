use lib::{IteratorExt, itertools::Itertools};

fn main() {
    let input = include_str!("./input.txt").trim();
    println!("{}", part1(input));
    println!("{}", part2(input));
}

fn part1(input: &str) -> String {
    let [seed, start, length] = input
        .lines()
        .map(|l| l.split_once(": ").unwrap().1)
        .collect_array()
        .unwrap();
    let start: usize = start.parse().unwrap();
    let length: usize = length.parse().unwrap();
    let mut password = seed.to_string();

    for n in 1.. {
        println!("{password}");
        if let Some(res) = password.get(start - 1..start + length - 1) {
            return res.to_string();
        }
        password.push_str(&password.bytes().skip(n - 1).take(n).rev().collect_string());
    }

    panic!()
}

fn position_of(i: usize, init: &str) -> u8 {
    if let Some(c) = init.as_bytes().get(i) {
        return *c;
    }
    let step = (((((i - init.len()) as f64) * 8.0 + 1.0).sqrt() - 1.0) / 2.0) as usize;
    let j = ((step + 1) * (step + 2) / 2) + init.len();
    let res = j - i + step - 1;
    position_of(res, init)
}

fn part2(input: &str) -> String {
    let [seed, start, length] = input
        .lines()
        .map(|l| l.split_once(": ").unwrap().1)
        .collect_array()
        .unwrap();
    let start: usize = start.parse().unwrap();
    let start = start + 100000000000000;
    let length: usize = length.parse().unwrap();
    (start - 1..start + length - 1)
        .map(|i| position_of(i, seed))
        .collect_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let input = include_str!("./input.txt").trim();
        assert_eq!(part1(input), "mdjtkvmdqwdjwvmd");
        assert_eq!(part2(input), "wtkvvwjdqwtkdmvw");
    }
}
