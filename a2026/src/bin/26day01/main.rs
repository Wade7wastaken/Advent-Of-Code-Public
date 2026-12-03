use lib::itertools::Itertools;

fn main() {
    let input = include_str!("./input.txt").trim();
    println!("{}", part1(input));
    println!("{}", part2(input));
}

fn part1(input: &str) -> u32 {
    input
        .lines()
        .map(|l| l.parse::<u32>().unwrap())
        .counts()
        .into_iter()
        .k_largest_by_key(3, |a| a.1)
        .map(|(a, _)| a)
        .product()
}

fn part2(input: &str) -> u32 {
    input
        .lines()
        .map(|l| l.parse::<u32>().unwrap())
        .counts()
        .into_iter()
        .k_smallest_by_key(3, |a| a.1)
        .map(|(a, _)| a)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let input = include_str!("./input.txt").trim();
        assert_eq!(part1(input), 165807936);
        assert_eq!(part2(input), 302342992);
    }
}
