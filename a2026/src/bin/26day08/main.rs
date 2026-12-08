use lib::{IteratorExt, itertools::Itertools};

fn main() {
    let input = include_str!("./input.txt").trim();
    println!("{}", part1(input));
    println!("{}", part2(input));
}

fn parse(input: &str) -> (&str, usize, usize) {
    let [seed, start, length] = input
        .lines()
        .map(|l| l.split_once(": ").unwrap().1)
        .collect_array()
        .unwrap();
    (seed, start.parse().unwrap(), length.parse().unwrap())
}

fn position_of(mut i: usize, init: &str) -> u8 {
    loop {
        if let Some(c) = init.as_bytes().get(i) {
            return *c;
        }
        let step = (((((i - init.len()) as f64) * 8.0 + 1.0).sqrt() - 1.0) / 2.0) as usize;
        let j = ((step + 1) * (step + 2) / 2) + init.len();
        i = j - i + step - 1;
    }
}

fn part1(input: &str) -> String {
    let (seed, start, length) = parse(input);
    (start - 1..start + length - 1)
        .map(|i| position_of(i, seed))
        .collect_string()
}

fn part2(input: &str) -> String {
    let (seed, start, length) = parse(input);
    let start = start + 100000000000000;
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
