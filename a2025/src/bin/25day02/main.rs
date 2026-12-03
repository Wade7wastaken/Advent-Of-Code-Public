use std::iter;

use lib::{defer, itertools::Itertools};

fn main() {
    let input = include_str!("./input.txt").trim();
    println!("{}", part1(input));
    println!("{}", part2(input));
}

const fn is_repeated_twice(n: u64) -> bool {
    let digit_len = n.ilog10() + 1;
    if !digit_len.is_multiple_of(2) {
        return false;
    }
    let power = 10u64.pow(digit_len / 2);
    n / power == n % power
}

fn valid_sum(input: &str, f: fn(u64) -> bool) -> u64 {
    input
        .split(',')
        .map(|range| {
            range
                .split('-')
                .map(|n| n.parse().unwrap())
                .collect_tuple()
                .unwrap()
        })
        .flat_map(|(start, end)| start..=end)
        .filter(|n| f(*n))
        .sum()
}

fn part1(input: &str) -> u64 {
    valid_sum(input, is_repeated_twice)
}

fn is_repeated(n: u64) -> bool {
    let digit_len = n.ilog10() + 1;

    (1..=digit_len / 2)
        .filter(|i| digit_len.is_multiple_of(*i))
        .map(|i| 10u64.pow(i))
        .any(|power| {
            let mut m = n;
            iter::from_fn(|| (m != 0).then(|| defer!(m % power; m /= power))).all_equal()
        })
}

fn part2(input: &str) -> u64 {
    valid_sum(input, is_repeated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let input = include_str!("./input.txt").trim();
        assert_eq!(part1(input), 8576933996);
        assert_eq!(part2(input), 25663320831);
    }
}
